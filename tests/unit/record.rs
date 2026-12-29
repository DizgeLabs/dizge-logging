//! The lines `JsonLayer` writes.

use std::io::{self, Write};
use std::sync::mpsc::{Sender, channel};

use dizge_logging::{
    Environment, JsonLayer, LogLevel, LoggingConfig, debug, error, info, trace, warn,
};
use jiff::Timestamp;
use serde_json::{Value, json};
use tracing_subscriber::layer::SubscriberExt;

struct Output(Sender<Vec<u8>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.send(bytes.to_vec()).map_err(io::Error::other)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn config() -> LoggingConfig {
    LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::Trace,
    }
}

fn log_to(output: Output, config: &LoggingConfig, log: impl FnOnce()) {
    let subscriber = tracing_subscriber::registry().with(JsonLayer::new(config, output));
    tracing::subscriber::with_default(subscriber, log);
}

fn output_of(config: &LoggingConfig, log: impl FnOnce()) -> String {
    let (sender, receiver) = channel();
    log_to(Output(sender), config, log);
    String::from_utf8(receiver.try_iter().flatten().collect()).expect("the output is UTF-8")
}

/// Fails unless `log` causes exactly one record.
fn record_of(config: &LoggingConfig, log: impl FnOnce()) -> Value {
    serde_json::from_str(&output_of(config, log)).expect("the output is one record")
}

#[test]
fn a_record_carries_the_event_and_the_service() {
    let mut record = record_of(&config(), || {
        info!("media.image.resized", image.id = "104233", "Image resized");
    });
    let timestamp = record["timestamp"].take();

    assert_eq!(
        record,
        json!({
            "timestamp": null,
            "severity_text": "INFO",
            "severity_number": 9,
            "otel.event.name": "media.image.resized",
            "otel.scope.name": "unit::record",
            "message": "Image resized",
            "image.id": "104233",
            "service.name": "media-service",
            "service.version": "1.2.0",
            "deployment.environment.name": "test",
            "logging.type": "app",
        })
    );
    let timestamp = timestamp.as_str().expect("the timestamp is text");
    assert!(timestamp.parse::<Timestamp>().is_ok(), "{timestamp}");
    assert_eq!(timestamp.len(), "2026-03-02T10:30:00.123Z".len());
}

#[test]
fn each_level_states_its_severity() {
    let calls: [(fn(), &str, u8); 5] = [
        (|| trace!("m"), "TRACE", 1),
        (|| debug!("m"), "DEBUG", 5),
        (|| info!("media.image.resized", "m"), "INFO", 9),
        (|| warn!("media.resize.delayed", "m"), "WARN", 13),
        (|| error!("media.resize.failed", "m"), "ERROR", 17),
    ];

    for (log, text, number) in calls {
        let record = record_of(&config(), log);

        assert_eq!(record["severity_text"], text);
        assert_eq!(record["severity_number"], number);
    }
}

#[test]
fn each_environment_states_its_name() {
    let environments = [
        (Environment::Development, "development"),
        (Environment::Test, "test"),
        (Environment::Staging, "staging"),
        (Environment::Production, "production"),
    ];

    for (environment, name) in environments {
        let config = LoggingConfig {
            environment,
            ..config()
        };

        let record = record_of(&config, || debug!("m"));

        assert_eq!(record["deployment.environment.name"], name);
    }
}

#[test]
fn a_record_below_the_level_is_not_written() {
    let config = LoggingConfig {
        level: LogLevel::Warn,
        ..config()
    };

    let output = output_of(&config, || {
        info!("media.image.resized", "m");
        warn!("media.resize.delayed", "m");
        error!("media.resize.failed", "m");
    });

    assert_eq!(output.lines().count(), 2);
    assert!(!output.contains("INFO"));
}

#[test]
fn a_value_keeps_its_type() {
    let record = record_of(&config(), || {
        debug!(
            text = "842",
            integer = -842,
            large = u64::MAX,
            decimal = 0.5,
            flag = true,
            "m"
        );
    });

    assert_eq!(record["text"], "842");
    assert_eq!(record["integer"], -842);
    assert_eq!(record["large"], u64::MAX);
    assert_eq!(record["decimal"], 0.5);
    assert_eq!(record["flag"], true);
}

#[test]
fn a_field_without_a_value_is_not_written() {
    let record = record_of(&config(), || {
        debug!(empty = "", none = None::<u8>, nan = f64::NAN, "m");
    });

    for name in ["empty", "none", "nan"] {
        assert_eq!(record.get(name), None, "{name}");
    }
}

#[test]
fn a_caller_replaces_the_type_of_the_record_and_nothing_else_of_it() {
    let record = record_of(&config(), || {
        info!(
            "media.quota.changed",
            logging.type = "audit",
            service.name = "another-service",
            severity_text = "ERROR",
            timestamp = "yesterday",
            "m",
        );
    });

    assert_eq!(record["logging.type"], "audit");
    assert_eq!(record["service.name"], "media-service");
    assert_eq!(record["severity_text"], "INFO");
    assert_ne!(record["timestamp"], "yesterday");
}

#[test]
fn the_event_of_another_library_names_its_source() {
    let record = record_of(
        &config(),
        || tracing::info!(target: "hyper::client", "connected to {}", "storage"),
    );

    assert_eq!(record["otel.scope.name"], "hyper::client");
    assert_eq!(record["message"], "connected to storage");
    assert_eq!(record.get("otel.event.name"), None);
}

#[test]
fn an_event_without_a_message_still_has_the_field() {
    let record = record_of(&config(), || tracing::info!(attempt = 2));

    assert_eq!(record["message"], "");
}

#[test]
fn a_record_is_one_line_whatever_its_values_hold() {
    let output = output_of(&config(), || {
        info!("media.image.resized", note = "first\nsecond", "m");
    });

    assert_eq!(output.lines().count(), 1);
    assert!(output.ends_with("}\n"));
}

#[test]
fn a_failing_output_does_not_fail_the_service() {
    let (sender, receiver) = channel();
    drop(receiver);

    log_to(Output(sender), &config(), || {
        info!("media.image.resized", "m");
    });
}
