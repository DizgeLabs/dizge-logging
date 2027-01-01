//! A panic of a real process.

use std::process::Command;

use serde_json::Value;

fn panics_of_a_service(backtrace: &str) -> Vec<Value> {
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--example", "panicking_service"])
        .env("RUST_BACKTRACE", backtrace)
        .env_remove("RUST_LIB_BACKTRACE")
        .output()
        .expect("cargo runs the example");

    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    serde_json::Deserializer::from_slice(&output.stdout)
        .into_iter()
        .map(|record| record.expect("stdout holds only records"))
        .collect()
}

#[test]
fn a_panic_is_a_record_of_the_request_it_ended() {
    let records = panics_of_a_service("0");
    assert_eq!(records.len(), 2);

    let record = &records[0];
    assert_eq!(record["severity_text"], "ERROR");
    assert_eq!(record["otel.event.name"], "process.thread.panicked");
    assert_eq!(record["error.type"], "panic");
    assert_eq!(
        record["exception.message"],
        "no answer from s3://[redacted]storage"
    );
    assert_eq!(record["exception.stacktrace"], Value::Null);
    assert_eq!(
        record["code.file.path"],
        "tests/integration/panicking_service.rs"
    );
    assert_eq!(record["code.line.number"], 20);
    assert_eq!(record["image.id"], 5);
    assert_eq!(record["service.name"], "images");

    assert_eq!(records[1]["exception.message"], "a panic without a text");
    assert_eq!(records[1]["service.name"], "media-service");
}

#[test]
fn a_panic_carries_a_backtrace_when_the_environment_asks_for_it() {
    for record in panics_of_a_service("1") {
        let backtrace = record["exception.stacktrace"].as_str();

        assert!(backtrace.is_some_and(|text| text.contains("panicking_service::main")));
    }
}
