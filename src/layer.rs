use std::io::Write;
use std::sync::{Mutex, PoisonError};

use serde_json::{Map, Value};
use tracing::{Event, Metadata, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;

use crate::record::{identity_of, level_of, record_of};
use crate::{LogLevel, LoggingConfig};

#[derive(Debug)]
pub struct JsonLayer<W> {
    level: LogLevel,
    identity: Map<String, Value>,
    output: Mutex<W>,
}

impl<W> JsonLayer<W> {
    pub fn new(config: &LoggingConfig, output: W) -> Self {
        Self {
            level: config.level,
            identity: identity_of(config),
            output: Mutex::new(output),
        }
    }
}

impl<S: Subscriber, W: Write + 'static> Layer<S> for JsonLayer<W> {
    fn enabled(&self, metadata: &Metadata<'_>, _: Context<'_, S>) -> bool {
        level_of(*metadata.level()) >= self.level
    }

    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let line = format!("{}\n", record_of(event, &self.identity));
        let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = output.write_all(line.as_bytes());
    }
}
