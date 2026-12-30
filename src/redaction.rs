//! Credentials stay out of a record, whatever a caller or a library writes.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

pub(crate) const REDACTED: &str = "[redacted]";

/// The end of a name that holds a secret: `db_password`, `accessToken`, `x-api-key`, `api.key`.
const SECRET_NAME: &str = r"(?i:api[-_.]?key|access[-_.]?key|private[-_.]?key|session[-_.]?id|password[-_.]?hash|authorization|cookie|otp|passphrase|passwd|password|pin|pwd|secret|token)";

static SECRET_FIELD: LazyLock<Regex> = LazyLock::new(|| regex(&format!("{SECRET_NAME}$")));

/// Each pattern keeps its first group, the part that says what was removed.
static CREDENTIALS: LazyLock<[Regex; 5]> = LazyLock::new(|| {
    [
        // postgres://user:password@host
        regex(r"(://)[^/?#\s]*@"),
        // Authorization: Basic dXNlcjpwYXNz
        regex(r#"((?i:authorization|cookie)[\\"']*\s*[=:]\s*[\\"']*)[^\\"'\r\n]+"#),
        // Bearer 2YotnFZFEjr1zCsicMWpAA, and a short one if it has a digit: not "Bearer token".
        regex(r"((?i:bearer)\s+)(?:[\w.~+/-]{16,}|[a-zA-Z_.~+/-]*\d[\w.~+/-]*)=*"),
        regex(r"()eyJ[\w-]+\.[\w-]+\.[\w-]*"),
        // token=abc
        regex(&format!(
            r#"(?x)
            ( {SECRET_NAME} [\\"']* \s* [=:] \s* )
            (?: \w+ \( \s* )*                            # Some(
            (?: b? " (?: [^"\\] | \\. )* "?               # "abc"
              | \\+ " [^"]* "?                           # \"abc\"
              | ' [^']* '?                               # 'abc'
              | \[ \s* \d+ , [\d,\s]* \] [^\s&;"']*      # [104, 117]
              | [^\s&;"']+                               # abc
            )"#
        )),
    ]
});

pub(crate) fn is_secret(name: &str) -> bool {
    SECRET_FIELD.is_match(name)
}

/// What a record keeps of a value.
pub(crate) fn redacted(name: &str, value: Value) -> Value {
    match value {
        _ if is_secret(name) => REDACTED.into(),
        Value::String(text) => without_credentials(text).into(),
        value => value,
    }
}

fn without_credentials(mut text: String) -> String {
    for pattern in &*CREDENTIALS {
        if pattern.is_match(&text) {
            text = pattern.replace_all(&text, "${1}[redacted]").into_owned();
        }
    }
    text
}

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern is valid")
}
