//! The process that `panic.rs` runs.

use std::error::Error;
use std::panic::panic_any;
use std::thread;

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure, context, service};

fn main() -> Result<(), Box<dyn Error>> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::Error,
    })?;

    let request = thread::spawn(|| {
        let _images = service("images").entered();
        let _request = context!(image.id = 5).entered();
        panic!("no answer from s3://app:hunter2@storage");
    });
    assert!(request.join().is_err());

    let worker = thread::spawn(|| panic_any(5));
    assert!(worker.join().is_err());
    Ok(())
}
