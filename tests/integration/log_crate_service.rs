//! The process that `log_crate.rs` runs: some of its libraries write through the `log` crate.

use std::env;
use std::error::Error;

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure, context, info, service};
use log::{Level, Log, Metadata, Record};
use tracing::subscriber::set_global_default;
use tracing_subscriber::registry;

struct OtherLogger;

impl Log for OtherLogger {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        false
    }

    fn log(&self, _: &Record<'_>) {}

    fn flush(&self) {}
}

fn main() -> Result<(), Box<dyn Error>> {
    let config = LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::from_env()?,
    };
    match env::args().nth(1).as_deref() {
        Some("other-logger") => log::set_logger(&OtherLogger)?,
        Some("other-subscriber") => {
            set_global_default(registry())?;
            assert!(configure(&config).is_err());
            // Refused, `configure` left the logger to the service.
            log::set_logger(&OtherLogger)?;
            return Ok(());
        }
        _ => {}
    }
    configure(&config)?;

    let _images = service("images").entered();
    let _request = context!(image.id = 5).entered();
    log::error!(target: "redis::client", "lost redis://media:hunter2@cache:6379");
    log::info!(target: "rustls::client", "handshake done");
    assert!(!log::log_enabled!(target: "rustls::client", Level::Info));
    info!("media.image.resized", "Image resized");
    log::debug!(target: "redis::client", "connected again");
    Ok(())
}
