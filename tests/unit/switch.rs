//! The level of a running process.

use std::sync::mpsc::channel;
use std::thread;

use dizge_logging::{JsonLayer, LogLevel, LoggingConfig, debug, error, info, trace, warn};
use tracing_subscriber::layer::SubscriberExt;

use crate::common::{Output, config};

fn log_at_each_level() {
    trace!("m");
    debug!("m");
    info!("media.image.resized", "m");
    warn!("media.resize.delayed", "m");
    error!("media.resize.failed", "m");
}

#[test]
fn a_new_level_reaches_calls_that_already_ran() {
    let config = LoggingConfig {
        level: LogLevel::Info,
        ..config()
    };
    let (sender, receiver) = channel();
    let layer = JsonLayer::new(&config, Output(sender));
    let level = layer.level_switch();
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
    let layer = JsonLayer::new(&config(), Output(sender));
    let level = layer.level_switch();

    tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
        let clone = level.clone();
        thread::spawn(move || clone.set(LogLevel::Warn))
            .join()
            .expect("the thread ends");
        log_at_each_level();
    });

    assert_eq!(receiver.try_iter().count(), 2);
}
