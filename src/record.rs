//! A record, built from an event of `tracing`.

use std::error::Error;
use std::fmt::Debug;

use jiff::Timestamp;
use serde_json::{Map, Number, Value, json};
use tracing::field::{Field, Visit};
use tracing::span::Attributes;
use tracing::{Event, Level};
use tracing_log::NormalizeEvent;

use crate::event::is_event_name;
use crate::exception::Exception;
use crate::redaction::{is_secret, redacted};
use crate::trace::active_span;
use crate::{LogLevel, LoggingConfig};

/// The fields that only the library fills: what a caller writes under these names is dropped.
const OF_THE_LIBRARY: &[&str] = &[
    "logging.truncated",
    "otel.event.name",
    "span_id",
    "trace_id",
];

/// The fields that `tracing_log` adds to an event of the `log` crate.
const OF_THE_LOG_CRATE: &[&str] = &["log.file", "log.line", "log.module_path", "log.target"];

#[derive(Default)]
pub(crate) struct Fields(Map<String, Value>);

/// The name that `service` gives to the records inside it.
pub(crate) struct ServiceName(pub(crate) String);

impl Fields {
    pub(crate) fn of_span(attributes: &Attributes<'_>) -> Self {
        let mut fields = Self::default();
        attributes.record(&mut fields);
        fields
    }

    pub(crate) fn extend(&mut self, other: &Self) {
        self.0.extend(other.0.clone());
    }

    pub(crate) fn text(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.as_str()
    }

    fn insert(&mut self, name: &str, value: impl Into<Value>) {
        self.0.insert(name.into(), redacted(name, value.into()));
    }

    fn insert_exception(&mut self, exception: &Exception) {
        // The class a caller writes wins, before or after the error.
        self.0
            .entry("error.type")
            .or_insert(json!(exception.error_type));
        self.insert("exception.message", exception.message.as_str());
        if let Some(name) = exception.type_name {
            self.insert("exception.type", name);
        }
        if let Some(chain) = &exception.chain {
            self.insert("exception.stacktrace", chain.as_str());
        }
    }
}

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        if !value.is_empty() {
            self.insert(field.name(), value);
        }
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.insert(field.name(), value);
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.insert(field.name(), value);
    }

    fn record_f64(&mut self, field: &Field, value: f64) {
        // JSON has no NaN and no infinity.
        if let Some(number) = Number::from_f64(value) {
            self.insert(field.name(), number);
        }
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.insert(field.name(), value);
    }

    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.insert(field.name(), format!("{value:?}"));
    }

    fn record_error(&mut self, field: &Field, value: &(dyn Error + 'static)) {
        if is_secret(field.name()) {
            // As an exception it would leave under names that hold no secret.
            self.insert(field.name(), value.to_string());
            return;
        }
        match value.downcast_ref::<Exception>() {
            Some(exception) => self.insert_exception(exception),
            None => self.insert_exception(&Exception::unclassified(value)),
        }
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

pub(crate) fn record_of(
    event: &Event<'_>,
    context: Fields,
    identity: Map<String, Value>,
) -> Map<String, Value> {
    let mut fields = context;
    event.record(&mut fields);
    let mut record = fields.0;
    for name in OF_THE_LIBRARY {
        record.remove(*name);
    }
    record.entry("message").or_insert(json!(""));
    record.entry("logging.type").or_insert(json!("app"));

    let library = event.normalized_metadata();
    if library.is_some() {
        for name in OF_THE_LOG_CRATE {
            record.remove(*name);
        }
    }
    let metadata = library.as_ref().unwrap_or_else(|| event.metadata());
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
    if let Some(span) = active_span(metadata) {
        record.insert("trace_id".into(), json!(span.trace_id().to_string()));
        record.insert("span_id".into(), json!(span.span_id().to_string()));
    }
    record.extend(identity);
    record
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
