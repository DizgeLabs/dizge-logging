//! `configure` and the stdout of a process.

use std::fs::File;
use std::process::{Child, Command, Output, Stdio};

use dizge_logging::{AlreadyConfigured, Environment, LogLevel, LoggingConfig, configure};
use serde_json::Value;

fn run_service(log_level: Option<&str>, stdout: impl Into<Stdio>) -> Output {
    let mut service = Command::new(env!("CARGO"));
    service.args(["run", "--quiet", "--example", "service"]);
    match log_level {
        Some(name) => service.env("LOG_LEVEL", name),
        None => service.env_remove("LOG_LEVEL"),
    };
    let service = service.stdout(stdout).stderr(Stdio::piped()).spawn();
    service
        .and_then(Child::wait_with_output)
        .expect("cargo runs the example")
}

fn messages_of(log_level: Option<&str>) -> Vec<Value> {
    serde_json::Deserializer::from_slice(&run_service(log_level, Stdio::piped()).stdout)
        .into_iter::<Value>()
        .map(|record| record.expect("stdout holds only records")["message"].clone())
        .collect()
}

#[test]
fn the_environment_names_the_level_of_a_service() {
    let (selected, resized) = ("Storage selected", "Image resized");
    // The service resizes twice and opens DEBUG in between.
    let at_info = [resized, selected, resized];

    assert_eq!(messages_of(None), at_info);
    assert_eq!(messages_of(Some(" ")), at_info);
    assert_eq!(
        messages_of(Some("debug")),
        [selected, resized, selected, resized]
    );
    assert_eq!(messages_of(Some("ERROR")), [selected, resized]);
}

#[test]
fn a_service_does_not_start_with_a_level_that_does_not_exist() {
    let output = run_service(Some("DEBG"), Stdio::piped());

    assert!(!output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("DEBG"));
}

#[test]
fn a_record_that_stdout_refuses_goes_to_stderr() {
    let full_disk = File::options().write(true).open("/dev/full");

    let output = run_service(Some("INFO"), full_disk.expect("Linux has /dev/full"));

    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("a record did not reach stdout: No space left"));
    assert_eq!(stderr.matches(r#""message":"Image resized""#).count(), 2);
}

#[test]
fn logging_is_configured_once() {
    let config = LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::Info,
    };

    assert!(configure(&config).is_ok());
    assert_eq!(configure(&config).err(), Some(AlreadyConfigured));
}
