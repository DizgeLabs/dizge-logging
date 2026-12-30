//! One summary record for each request of an axum service.

use std::error::Error;
use std::net::SocketAddr;
use std::thread;
use std::time::Instant;

use axum::extract::{ConnectInfo, MatchedPath, OriginalUri, Request};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use opentelemetry::global::get_text_map_propagator;
use opentelemetry_http::HeaderExtractor;
use tracing::field::Empty;
use tracing::{Instrument, Span, info_span};

use crate::exception::Exception;
use crate::propagation::CORRELATION_ID;
use crate::redaction::{REDACTED, is_secret};
use crate::{ClassifiedError, context, correlation_id_of, error, info, warn};

const PROBES: [&str; 2] = ["/healthz", "/metrics"];

struct Summary {
    started: Instant,
    method: Method,
    route: Option<String>,
    path: String,
    client: Option<String>,
    status: Option<StatusCode>,
    failure: Option<Exception>,
}

impl Summary {
    fn of(request: &Request) -> Self {
        let extensions = request.extensions();
        Self {
            started: Instant::now(),
            method: request.method().clone(),
            route: extensions
                .get::<MatchedPath>()
                .map(|route| route.as_str().into()),
            path: path_of(request),
            client: extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|client| client.ip().to_string()),
            status: None,
            failure: None,
        }
    }

    fn error_type(&self) -> Option<String> {
        match (&self.failure, self.status) {
            (Some(failure), _) => Some(failure.error_type.into()),
            (None, Some(status)) if status.as_u16() < 400 => None,
            (None, Some(status)) => Some(status.as_str().into()),
            (None, None) if thread::panicking() => Some("panic".into()),
            (None, None) => Some("cancelled".into()),
        }
    }
}

/// Runs even when the handler panics, or when the client leaves before the response.
impl Drop for Summary {
    fn drop(&mut self) {
        let duration = self.started.elapsed().as_secs_f64();
        let failed = match self.status {
            Some(status) => status.is_server_error(),
            None => thread::panicking(),
        };
        let span = Span::current();
        if let Some(status) = self.status {
            // OpenTelemetry keeps an unsigned number as text.
            span.record("http.response.status_code", i64::from(status.as_u16()));
        }
        if failed {
            span.record("otel.status_code", "error");
        }

        let _summary = context!(
            http.request.method = self.method.as_str(),
            http.route = self.route.as_deref(),
            url.path = self.path.as_str(),
            http.response.status_code = self.status.map(|status| status.as_u16()),
            client.address = self.client.as_deref(),
            duration_ms = (duration * 1e6).round() / 1e3,
            error.type = self.error_type(),
            exception = self.failure.as_ref().map(|failure| failure as &dyn Error),
        )
        .entered();

        let probe = PROBES.contains(&self.path.as_str());
        match (probe, failed) {
            (true, true) => warn!("http.probe.failed", "Probe request failed"),
            (true, false) => {}
            (false, true) => error!("http.request.completed", "HTTP request failed"),
            (false, false) => info!("http.request.completed", "HTTP request completed"),
        }
    }
}

/// `Router::layer(from_fn(log_request))`, after the routes.
pub async fn log_request(request: Request, next: Next) -> Response {
    let incoming = request
        .headers()
        .get(CORRELATION_ID)
        .and_then(|id| id.to_str().ok());
    let context = context!(correlation_id = correlation_id_of(incoming));
    let span = context.in_scope(|| span_of(&request));
    async move {
        let mut summary = Summary::of(&request);
        let mut response = next.run(request).await;
        summary.status = Some(response.status());
        summary.failure = response.extensions_mut().remove();
        response
    }
    .instrument(span)
    .await
}

/// The path as the client wrote it, but `/reset/[redacted]` for the route `/reset/{token}`.
fn path_of(request: &Request) -> String {
    let extensions = request.extensions();
    // A nested router sees a shorter path than the route it belongs to.
    let original = extensions.get::<OriginalUri>();
    let path = original.map_or(request.uri(), |uri| &uri.0).path();
    let Some(route) = extensions.get::<MatchedPath>() else {
        return path.into();
    };

    let mut patterns = route.as_str().split('/');
    let mut pattern = "";
    let segments = path.split('/').map(|segment| {
        // `{*rest}`, always the last one, stands for all segments that are left.
        pattern = patterns.next().unwrap_or(pattern);
        match pattern.split_once('{') {
            Some((_, name)) if is_secret(name.trim_end_matches('}')) => REDACTED,
            _ => segment,
        }
    });
    segments.collect::<Vec<_>>().join("/")
}

/// The OpenTelemetry span of the request, a child of the one in its `traceparent`.
fn span_of(request: &Request) -> Span {
    let headers = HeaderExtractor(request.headers());
    let caller = get_text_map_propagator(|propagator| propagator.extract(&headers));
    let _caller = caller.attach();

    let method = request.method().as_str();
    let route = request.extensions().get().map(MatchedPath::as_str);
    let name = match route {
        Some(route) => format!("{method} {route}"),
        None => method.into(),
    };
    info_span!(
        "request",
        otel.name = name,
        otel.kind = "server",
        otel.status_code = Empty,
        http.request.method = method,
        http.route = route,
        http.response.status_code = Empty,
    )
}

/// A response whose summary record tells `error`.
pub fn failure_response<E: ClassifiedError>(error: &E, response: impl IntoResponse) -> Response {
    let mut response = response.into_response();
    let failure = Exception::classified(error);
    response.extensions_mut().insert(failure);
    response
}
