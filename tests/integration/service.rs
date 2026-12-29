//! The process that `configure.rs` runs.

use dizge_logging::{
    AlreadyConfigured, Environment, LogLevel, LoggingConfig, configure, debug, info,
};

fn main() -> Result<(), AlreadyConfigured> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::Info,
    })?;

    info!("media.image.resized", "Image resized");
    debug!("Storage selected");
    Ok(())
}
