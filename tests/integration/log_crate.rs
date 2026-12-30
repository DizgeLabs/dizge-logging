//! The records of libraries that write through the `log` crate.

use std::process::{Command, Output};

use serde_json::{Deserializer, Value, json};

fn run_service(log_level: &str, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--example", "log_crate_service", "--"])
        .args(arguments)
        .env("LOG_LEVEL", log_level)
        .output()
        .expect("cargo runs the example")
}

fn records_at(log_level: &str) -> Vec<Value> {
    let output = run_service(log_level, &[]);
    assert!(output.status.success(), "{output:?}");
    Deserializer::from_slice(&output.stdout)
        .into_iter()
        .map(|record| record.expect("stdout holds only records"))
        .collect()
}

fn messages_at(log_level: &str) -> Vec<Value> {
    let records = records_at(log_level);
    records.iter().map(|it| it["message"].clone()).collect()
}

#[test]
fn a_record_of_the_log_crate_is_like_any_other() {
    let mut lost = records_at("ERROR").remove(0);
    let lost = lost.as_object_mut().expect("a record is an object");
    lost.remove("timestamp");

    assert_eq!(
        json!(lost),
        json!({
            "deployment.environment.name": "test",
            "image.id": 5,
            "logging.type": "app",
            "message": "lost redis://[redacted]cache:6379",
            "otel.scope.name": "redis::client",
            "service.name": "media-service",
            "service.version": "1.2.0",
            "severity_number": 17,
            "severity_text": "ERROR",
        })
    );
}

#[test]
fn the_level_of_a_library_holds_for_the_log_crate() {
    let lost = "lost redis://[redacted]cache:6379";

    assert_eq!(messages_at("ERROR"), [lost]);
    assert_eq!(messages_at("INFO"), [lost, "Image resized"]);
    // At TRACE the libraries of the redaction write too: heard, they would lock the service.
    assert_eq!(
        messages_at("TRACE"),
        [lost, "Image resized", "connected again"]
    );
}

#[test]
fn a_service_with_another_logger_does_not_start() {
    let output = run_service("INFO", &["other-logger"]);

    assert!(!output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("AlreadyConfigured"));
}

#[test]
fn a_refused_configuration_installs_no_logger() {
    let output = run_service("INFO", &["other-subscriber"]);

    assert!(output.status.success(), "{output:?}");
}
