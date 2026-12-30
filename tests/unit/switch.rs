//! The level of a running process.

use std::io::sink;
use std::sync::mpsc::channel;
use std::thread;

use dizge_logging::{
    LevelSwitch, LogLevel, LoggingConfig, context, debug, error, info, json_layer, trace, warn,
};
use serde_json::Value;
use tracing::{Level, enabled, event};
use tracing_subscriber::layer::SubscriberExt;

use crate::common::{Output, config};

fn log_at_each_level() {
    trace!("m");
    debug!("m");
    info!("media.image.resized", "m");
    warn!("media.resize.delayed", "m");
    error!("media.resize.failed", "m");
}

/// What each library writes, as `target LEVEL`, after `change`.
fn written_by_libraries(change: impl FnOnce(&LevelSwitch)) -> Vec<String> {
    let (sender, receiver) = channel();
    let layer = json_layer(&config(), Output(sender));
    let level = layer.filter().clone();
    let log = || {
        event!(target: "hyper::proto", Level::INFO, "m");
        event!(target: "hyper::proto", Level::WARN, "m");
        event!(target: "hyper_util::client", Level::DEBUG, "m");
        event!(target: "hyper_util::client", Level::WARN, "m");
        event!(target: "hyper_images::resize", Level::DEBUG, "m");
        event!(target: "opentelemetry-otlp", Level::DEBUG, "m");
        event!(target: "sqlx::query", Level::DEBUG, "m");
        event!(target: "sqlx::query", Level::WARN, "m");
    };

    tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
        log();
        let _before = receiver.try_iter().count();
        change(&level);
        log();
    });

    let records = receiver.try_iter().map(|line| {
        let record: Value = serde_json::from_slice(&line).expect("each line is a record");
        let [target, level] = ["otel.scope.name", "severity_text"].map(|name| &record[name]);
        format!("{target} {level}").replace('"', "")
    });
    records.collect()
}

#[test]
fn a_new_level_reaches_calls_that_already_ran() {
    let config = LoggingConfig {
        level: LogLevel::Info,
        ..config()
    };
    let (sender, receiver) = channel();
    let layer = json_layer(&config, Output(sender));
    let level = layer.filter().clone();
    let written = || receiver.try_iter().count();

    tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
        log_at_each_level();
        assert_eq!(written(), 3);

        level.set(LogLevel::Trace);
        log_at_each_level();
        assert_eq!(written(), 5);

        level.set(LogLevel::Error);
        log_at_each_level();
        assert_eq!(written(), 1);
    });
}

#[test]
fn a_clone_in_another_thread_changes_the_same_level() {
    let (sender, receiver) = channel();
    let layer = json_layer(&config(), Output(sender));
    let level = layer.filter().clone();

    tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
        let clone = level.clone();
        thread::spawn(move || clone.set(LogLevel::Warn))
            .join()
            .expect("the thread ends");
        log_at_each_level();
    });

    assert_eq!(receiver.try_iter().count(), 2);
}

#[test]
fn a_network_library_writes_at_warn_whatever_the_level_of_the_process() {
    assert_eq!(
        written_by_libraries(|level| level.set(LogLevel::Trace)),
        [
            "hyper::proto WARN",
            "hyper_util::client WARN",
            "hyper_images::resize DEBUG",
            "sqlx::query DEBUG",
            "sqlx::query WARN",
        ]
    );
    assert_eq!(
        written_by_libraries(|level| level.set(LogLevel::Error)),
        [""; 0]
    );
}

#[test]
fn a_library_with_a_level_of_its_own_ignores_the_level_of_the_process() {
    let written = written_by_libraries(|level| {
        level.set_library("hyper-util", LogLevel::Debug);
        level.set_library("opentelemetry-otlp", LogLevel::Debug);
        level.set_library("sqlx", LogLevel::Error);
        level.set(LogLevel::Info);
    });

    assert_eq!(
        written,
        [
            "hyper::proto WARN",
            "hyper_util::client DEBUG",
            "hyper_util::client WARN",
            "opentelemetry-otlp DEBUG",
        ]
    );
}

#[test]
fn a_question_about_a_level_loses_no_record_after_it() {
    let quiet = LoggingConfig {
        level: LogLevel::Error,
        ..config()
    };
    let (sender, receiver) = channel();
    let subscriber = tracing_subscriber::registry()
        .with(json_layer(&config(), sink()))
        .with(json_layer(&quiet, Output(sender)));

    tracing::subscriber::with_default(subscriber, || {
        assert!(enabled!(Level::INFO));
        let _request = context!(image.id = 5).entered();
        assert!(enabled!(Level::INFO));
        error!("media.resize.failed", "m");
    });

    let record = receiver.try_recv().expect("the record is written");
    let record: Value = serde_json::from_slice(&record).expect("the line is a record");
    assert_eq!(record["image.id"], 5);
}
