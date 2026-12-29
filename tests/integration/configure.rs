//! `configure` and the stdout of a process.

use std::process::Command;

use dizge_logging::{AlreadyConfigured, Environment, LogLevel, LoggingConfig, configure};
use serde_json::Value;

#[test]
fn a_service_writes_its_records_to_stdout() {
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--example", "first_record"])
        .output()
        .expect("cargo runs the example");

    let record: Value = serde_json::from_slice(&output.stdout).expect("stdout is one record");
    assert_eq!(record["otel.event.name"], "media.image.resized");
}

#[test]
fn logging_is_configured_once() {
    let config = LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::Info,
    };

    assert_eq!(configure(&config), Ok(()));
    assert_eq!(configure(&config), Err(AlreadyConfigured));
}
