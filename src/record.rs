//! A record, built from an event of `tracing`.

use std::fmt::Debug;

use jiff::Timestamp;
use serde_json::{Map, Number, Value, json};
use tracing::field::{Field, Visit};
use tracing::{Event, Level};

use crate::event::is_event_name;
use crate::{LogLevel, LoggingConfig};

#[derive(Default)]
struct Fields(Map<String, Value>);

impl Fields {
    fn insert(&mut self, field: &Field, value: impl Into<Value>) {
        self.0.insert(field.name().into(), value.into());
    }
}

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        if !value.is_empty() {
            self.insert(field, value);
        }
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.insert(field, value);
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.insert(field, value);
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        // JSON has no NaN and no infinity.
        if let Some(number) = Number::from_f64(value) {
            self.insert(field, number);
        }
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.insert(field, value);
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.insert(field, format!("{value:?}"));
    }
}

pub(crate) fn identity_of(config: &LoggingConfig) -> Map<String, Value> {
    let mut identity = Map::new();

    identity.insert("service.name".into(), json!(&config.service_name));
    identity.insert("service.version".into(), json!(&config.service_version));
    identity.insert(
        "deployment.environment.name".into(),
        json!(config.environment.name()),
    );
    identity
}

pub(crate) fn record_of(event: &Event<'_>, identity: &Map<String, Value>) -> Value {
    let mut fields = Fields::default();
    event.record(&mut fields);
    let mut record = fields.0;
    record.entry("message").or_insert(json!(""));
    record.entry("logging.type").or_insert(json!("app"));

    let metadata = event.metadata();
    let level = level_of(*metadata.level());
    record.insert(
        "timestamp".into(),
        json!(format!("{:.3}", Timestamp::now())),
    );
    record.insert("severity_text".into(), json!(level.severity_text()));
    record.insert("severity_number".into(), json!(level.severity_number()));
    record.insert("otel.scope.name".into(), json!(metadata.target()));
    if is_event_name(metadata.name()) {
        record.insert("otel.event.name".into(), json!(metadata.name()));
    }
    record.extend(identity.clone());
    Value::Object(record)
}

pub(crate) fn level_of(level: Level) -> LogLevel {
    match level {
        Level::TRACE => LogLevel::Trace,
        Level::DEBUG => LogLevel::Debug,
        Level::INFO => LogLevel::Info,
        Level::WARN => LogLevel::Warn,
        Level::ERROR => LogLevel::Error,
    }
}
