use dizge_logging::{
    AlreadyConfigured, Environment, Instrument, LogLevel, LoggingConfig, configure, context,
    correlation_id_of, info,
};
use tokio::task::yield_now;

async fn resize(image_id: &str) {
    info!(
        "media.resize.started",
        image.id = image_id,
        "Resize started"
    );
    yield_now().await;
    info!("media.image.resized", image.id = image_id, "Image resized");
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), AlreadyConfigured> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::Info,
    })?;

    let first = context!(correlation_id = correlation_id_of(None));
    let second = context!(correlation_id = correlation_id_of(None));
    tokio::join!(
        resize("104233").instrument(first),
        resize("104234").instrument(second),
    );
    Ok(())
}
