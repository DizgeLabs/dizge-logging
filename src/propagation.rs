//! The ids that a request carries from one service to the next.

use http::HeaderMap;
use opentelemetry::global::get_text_map_propagator;
use opentelemetry_http::HeaderInjector;

use crate::current_correlation_id;

pub(crate) const CORRELATION_ID: &str = "x-correlation-id";

/// `client.get(url).headers(outgoing_headers())`
#[must_use]
pub fn outgoing_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    get_text_map_propagator(|propagator| propagator.inject(&mut HeaderInjector(&mut headers)));
    if let Some(id) = current_correlation_id().and_then(|id| id.parse().ok()) {
        headers.insert(CORRELATION_ID, id);
    }
    headers
}
