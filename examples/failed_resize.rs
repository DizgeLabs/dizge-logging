use std::io;

use dizge_logging::{
    AlreadyConfigured, ClassifiedError, Environment, LogLevel, LoggingConfig, configure, error,
    exception_of,
};

#[derive(Debug, thiserror::Error)]
enum ResizeError {
    #[error("the storage did not answer")]
    StorageUnreachable(#[source] io::Error),
}

impl ClassifiedError for ResizeError {
    fn error_type(&self) -> &'static str {
        match self {
            Self::StorageUnreachable(_) => "storage_unreachable",
        }
    }
}

fn resize() -> Result<(), ResizeError> {
    let refused = io::Error::new(io::ErrorKind::ConnectionRefused, "connection refused");
    Err(ResizeError::StorageUnreachable(refused))
}

fn main() -> Result<(), AlreadyConfigured> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::Info,
    })?;

    if let Err(error) = resize() {
        error!(
            "media.resize.failed",
            exception = exception_of(&error),
            image.id = "104233",
            "Resize failed"
        );
    }
    Ok(())
}
