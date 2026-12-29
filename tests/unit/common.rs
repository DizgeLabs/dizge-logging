//! A `JsonLayer` that writes to the test instead of stdout.

use std::io::{self, Write};
use std::sync::mpsc::{Sender, channel};

use dizge_logging::{Environment, JsonLayer, LogLevel, LoggingConfig};
use serde_json::Value;
use tracing_subscriber::layer::SubscriberExt;

pub(crate) struct Output(pub(crate) Sender<Vec<u8>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.send(bytes.to_vec()).map_err(io::Error::other)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) fn config() -> LoggingConfig {
    LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Test,
        level: LogLevel::Trace,
    }
}

pub(crate) fn log_to(output: Output, config: &LoggingConfig, log: impl FnOnce()) {
    let subscriber = tracing_subscriber::registry().with(JsonLayer::new(config, output));
    tracing::subscriber::with_default(subscriber, log);
}

pub(crate) fn output_of(config: &LoggingConfig, log: impl FnOnce()) -> String {
    let (sender, receiver) = channel();
    log_to(Output(sender), config, log);
    String::from_utf8(receiver.try_iter().flatten().collect()).expect("the output is UTF-8")
}

/// Fails unless `log` causes exactly one record.
pub(crate) fn record_of(config: &LoggingConfig, log: impl FnOnce()) -> Value {
    serde_json::from_str(&output_of(config, log)).expect("the output is one record")
}
