use std::error::Error;

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure, debug, info};

fn resize(image_id: &str) {
    debug!(image.id = image_id, "Storage selected");
    info!("media.image.resized", image.id = image_id, "Image resized");
}

fn main() -> Result<(), Box<dyn Error>> {
    let level = configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::from_env()?,
    })?;

    resize("104233");
    level.set(LogLevel::Debug);
    resize("104234");
    Ok(())
}
