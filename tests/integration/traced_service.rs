//! The process that `trace.rs` runs.

use std::error::Error;

use dizge_logging::{
    Environment, LogLevel, LoggingConfig, configure_with, context, error, service,
};
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use tracing::{Level, debug_span, enabled, info_span};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;

fn main() -> Result<(), Box<dyn Error>> {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let spans = tracing_opentelemetry::layer()
        .with_tracer(provider.tracer("media-service"))
        .with_filter(LevelFilter::INFO);
    configure_with(
        &LoggingConfig {
            service_name: "media-service".into(),
            service_version: "1.2.0".into(),
            environment: Environment::Test,
            level: LogLevel::Error,
        },
        spans,
    )?;

    // The answer is for this question only, not for the span after it.
    assert!(enabled!(Level::ERROR));
    info_span!("request").in_scope(|| {
        let _images = service("images").entered();
        let _request = context!(image.id = 5).entered();
        let _resize = info_span!("resize").entered();
        let _detail = debug_span!("detail").entered();
        error!("media.resize.failed", "Resize failed");
    });

    let finished = exporter.get_finished_spans()?;
    let [resize, request] = finished.as_slice() else {
        panic!("two spans are exported: {finished:?}");
    };
    assert_eq!(resize.parent_span_id, request.span_context.span_id());
    assert!(resize.events.is_empty(), "{:?}", resize.events);
    error!(
        "media.trace.exported",
        resize.trace_id = resize.span_context.trace_id().to_string(),
        resize.span_id = resize.span_context.span_id().to_string(),
        "Trace exported"
    );
    Ok(())
}
