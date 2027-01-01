//! A record for a person at a terminal.

use std::env;
use std::fmt::Write;

use serde_json::{Map, Value};

/// The fields without a `name=value` of their own.
const UNNAMED: &[&str] = &[
    "exception.stacktrace",
    "logging.type",
    "message",
    "otel.event.name",
    "otel.scope.name",
    "severity_number",
    "severity_text",
    "span_id",
    "timestamp",
    "trace_id",
];

/// `03:08:56.479Z  INFO Image resized [media.image.resized] image.id=5`
///
/// What the record says about the service is in it only if it differs from the program.
pub(crate) fn readable(record: &Map<String, Value>, program: &Map<String, Value>) -> String {
    let text = |name| {
        let value = record.get(name).and_then(Value::as_str);
        value.unwrap_or_default()
    };

    let (_, time) = text("timestamp").split_once('T').unwrap_or_default();
    let level = colored(text("severity_text"));
    let message = harmless(text("message"));
    let origin = match text("otel.event.name") {
        "" => text("otel.scope.name"),
        name => name,
    };
    let mut line = format!("{time} {level} {message} [{origin}]");

    for (name, value) in record {
        if !UNNAMED.contains(&name.as_str()) && program.get(name) != Some(value) {
            let _ = match value {
                Value::String(text) => write!(line, " {name}={text:?}"),
                value => write!(line, " {name}={value}"),
            };
        }
    }
    for cause in text("exception.stacktrace").lines() {
        line.push_str("\n    ");
        line.push_str(&harmless(cause));
    }
    line.push('\n');
    line
}

fn colored(level: &str) -> String {
    // https://no-color.org
    if env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return format!("{level:>5}");
    }
    let color = match level {
        "ERROR" => 31,
        "WARN" => 33,
        "INFO" => 32,
        "DEBUG" => 34,
        _ => 90,
    };
    format!("\u{1b}[{color}m{level:>5}\u{1b}[0m")
}

/// A control character of a text would move the cursor or recolor the terminal.
fn harmless(text: &str) -> String {
    text.replace(char::is_control, " ")
}
