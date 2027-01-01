//! The process that `console.rs` runs: a service on the machine of a developer.

use std::error::Error;
use std::io;

use dizge_logging::{
    Environment, LogLevel, LoggingConfig, configure_with, context, debug, error, info, service,
    trace, warn,
};
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::info_span;

#[derive(Debug, thiserror::Error)]
#[error("the storage did not answer")]
struct StorageUnreachable(#[source] io::Error);

fn main() -> Result<(), Box<dyn Error>> {
    let provider = SdkTracerProvider::builder().build();
    configure_with(
        &LoggingConfig {
            service_name: "media-service".into(),
            service_version: "1.2.0".into(),
            environment: Environment::Development,
            level: LogLevel::Trace,
        },
        tracing_opentelemetry::layer().with_tracer(provider.tracer("media-service")),
    )?;

    info_span!("request").in_scope(|| {
        let _request = context!(image.id = 5).entered();
        info!("media.image.resized", duration_ms = 842, "Image resized");
    });
    debug!(image.name = "my \u{1b}[31mcat.png", "Image named");
    tracing::trace!("one\r\ntwo \u{1b}[31mred");
    warn!(
        "media.storage.opened",
        storage.password = "hunter2",
        "Storage opened"
    );
    let cause = StorageUnreachable(io::Error::other("connection\trefused"));
    error!(
        "media.resize.failed",
        exception = &cause as &dyn Error,
        "Resize failed"
    );
    service("images").in_scope(|| debug!("Cache emptied"));
    trace!(detail = "x".repeat(70_000), "Pixels read");
    Ok(())
}
