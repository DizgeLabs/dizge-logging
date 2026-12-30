use std::error::Error;

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure_with, context, info};
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::info_span;

fn main() -> Result<(), Box<dyn Error>> {
    let provider = SdkTracerProvider::builder().build();
    let spans = tracing_opentelemetry::layer().with_tracer(provider.tracer("media-service"));
    configure_with(
        &LoggingConfig {
            service_name: "media-service".into(),
            service_version: "1.2.0".into(),
            environment: Environment::Development,
            level: LogLevel::from_env()?,
        },
        spans,
    )?;

    info!("media.service.started", "Service started");
    info_span!("request").in_scope(|| {
        let _request = context!(image.id = 5).entered();
        info!("media.image.received", "Image received");
        info_span!("resize").in_scope(|| info!("media.image.resized", "Image resized"));
    });

    provider.shutdown()?;
    Ok(())
}
