use dizge_logging::{
    AlreadyConfigured, Environment, LogLevel, LoggingConfig, configure, debug, info,
};

fn main() -> Result<(), AlreadyConfigured> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::Debug,
    })?;

    info!(
        "media.image.resized",
        image.id = "104233",
        duration_ms = 842,
        "Image resized"
    );
    debug!("Storage selected");
    Ok(())
}
