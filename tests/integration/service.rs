//! The process that `configure.rs` runs.

use std::error::Error;

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure, debug, info};

fn resize() {
    debug!("Storage selected");
    info!("media.image.resized", "Image resized");
}

fn main() -> Result<(), Box<dyn Error>> {
    let level = configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::from_env()?,
    })?;

    resize();
    level.set(LogLevel::Debug);
    resize();
    Ok(())
}
