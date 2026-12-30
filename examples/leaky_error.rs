use std::error::Error;
use std::io;

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure, error, info};

fn main() -> Result<(), Box<dyn Error>> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::Info,
    })?;

    info!(
        "media.storage.opened",
        storage.password = "hunter2",
        "Storage opened"
    );

    let error = io::Error::other("no answer from s3://app:hunter2@storage/images");
    let error: &dyn Error = &error;
    error!("media.resize.failed", exception = error, "Resize failed");
    Ok(())
}
