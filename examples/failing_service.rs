use std::error::Error;
use std::process::ExitCode;
use std::{io, thread};

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure, error, info};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::from_env()?,
    })?;

    if let Err(error) = serve() {
        error!(
            "media.service.failed",
            exception = &*error,
            "Service failed"
        );
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}

fn serve() -> Result<(), Box<dyn Error>> {
    let worker = thread::spawn(|| {
        let widths = [320, 640];
        let wanted = widths.len();
        info!(
            "media.image.resized",
            image.width = widths[wanted],
            "Image resized"
        );
    });
    if worker.join().is_err() {
        return Err(io::Error::other("the resize worker is gone").into());
    }
    Ok(())
}
