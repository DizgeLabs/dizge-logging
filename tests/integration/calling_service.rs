//! The process that `propagation.rs` runs: its image service calls its storage service.

use std::error::Error;
use std::net::SocketAddr;

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::routing::get;
use dizge_logging::{
    Environment, Instrument, LogLevel, LoggingConfig, configure_with, log_request, outgoing_headers,
};
use opentelemetry::KeyValue;
use opentelemetry::global::set_text_map_propagator;
use opentelemetry::trace::{SpanId, SpanKind, Status, TracerProvider};
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use reqwest::{Client, Response};
use tokio::net::TcpListener;

async fn read_file(storage: SocketAddr) -> Response {
    Client::new()
        .get(format!("http://{storage}/files/5"))
        .headers(outgoing_headers())
        .send()
        .await
        .expect("the storage answers")
}

async fn read_image(State(storage): State<SocketAddr>) -> &'static str {
    let file = tokio::spawn(read_file(storage).in_current_span())
        .await
        .expect("the task ends");
    assert_eq!(file.status(), StatusCode::SERVICE_UNAVAILABLE);
    "placeholder"
}

async fn started(service: Router) -> Result<SocketAddr, Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let service = service.layer(from_fn(log_request));
    tokio::spawn(axum::serve(listener, service).into_future());
    Ok(address)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    set_text_map_propagator(TraceContextPropagator::new());
    configure_with(
        &LoggingConfig {
            service_name: "media-service".into(),
            service_version: "1.2.0".into(),
            environment: Environment::Test,
            // At its lowest level the records are still only those of the two services.
            level: LogLevel::Trace,
        },
        tracing_opentelemetry::layer().with_tracer(provider.tracer("media-service")),
    )?;

    let broken = get(async || StatusCode::SERVICE_UNAVAILABLE);
    let storage = started(Router::new().route("/files/{id}", broken)).await?;
    let images = Router::new().route("/images/{id}", get(read_image));
    let images = started(images.with_state(storage)).await?;
    Client::new()
        .get(format!("http://{images}/images/5"))
        .header(
            "traceparent",
            "00-0af7651916cd43dd8448eb211c80319c-00f067aa0ba902b7-01",
        )
        .header("x-correlation-id", "01a2c406-60b2-72cb-86dd-a1b8642a7d35")
        .send()
        .await?;
    Client::new()
        .get(format!("http://{images}/"))
        .send()
        .await?;

    let finished = exporter.get_finished_spans()?;
    let [file, image, unknown] = finished.as_slice() else {
        panic!("each request is one span: {finished:?}");
    };
    assert_eq!(image.name, "GET /images/{id}");
    assert_eq!(image.span_kind, SpanKind::Server);
    assert_eq!(image.status, Status::Unset);
    assert_eq!(image.parent_span_id, SpanId::from(0x00f0_67aa_0ba9_02b7));
    assert_eq!(file.parent_span_id, image.span_context.span_id());
    assert_eq!(file.status, Status::error(""));
    assert_eq!(unknown.name, "GET");
    assert_ne!(
        unknown.span_context.trace_id(),
        image.span_context.trace_id()
    );
    for attribute in [
        KeyValue::new("http.request.method", "GET"),
        KeyValue::new("http.route", "/images/{id}"),
        KeyValue::new("http.response.status_code", 200),
    ] {
        assert!(image.attributes.contains(&attribute), "{image:?}");
    }
    Ok(())
}
