//! Credentials stay out of a record.

use std::error::Error;
use std::io;

use dizge_logging::{context, debug, error};

use crate::common::{config, output_of, record_of};

#[test]
fn a_field_with_a_secret_name_loses_its_value_whatever_its_type() {
    let record = record_of(&config(), || {
        debug!(
            password = "hunter2",
            db_password = "hunter2",
            storage.api_key = "hunter2",
            api.key = "hunter2",
            accessToken = "hunter2",
            http.request.header.authorization = "hunter2",
            pin = 1234,
            "m"
        );
    });

    for name in [
        "password",
        "db_password",
        "storage.api_key",
        "api.key",
        "accessToken",
        "http.request.header.authorization",
        "pin",
    ] {
        assert_eq!(record[name], "[redacted]", "{name}");
    }
}

#[test]
fn an_error_in_a_field_with_a_secret_name_leaves_nothing_behind() {
    let error = io::Error::other("hunter2");

    let line = output_of(&config(), || {
        debug!(db_password = &error as &dyn Error, "m");
    });

    assert!(line.contains(r#""db_password":"[redacted]""#), "{line}");
    assert!(!line.contains("hunter2"), "{line}");
}

#[test]
fn a_name_that_only_begins_with_a_secret_word_keeps_its_value() {
    let record = record_of(&config(), || {
        debug!(
            token_count = 7,
            max_tokens = 5,
            password_changed = true,
            "m"
        );
    });

    assert_eq!(record["token_count"], 7);
    assert_eq!(record["max_tokens"], 5);
    assert_eq!(record["password_changed"], true);
}

#[test]
fn a_text_loses_its_credentials_and_keeps_the_rest() {
    for (text, expected) in [
        (
            "postgres://app:p@ss@db:5432/images",
            "postgres://[redacted]db:5432/images",
        ),
        ("redis://:hunter2@cache", "redis://[redacted]cache"),
        (
            "Authorization: Basic dXNlcjpwYXNz",
            "Authorization: [redacted]",
        ),
        ("Cookie: a=1; b=2", "Cookie: [redacted]"),
        (
            r#"{"authorization": "Bearer abc", "size": 5}"#,
            r#"{"authorization": [redacted], "size": 5}"#,
        ),
        (
            "sent Bearer 2YotnFZFEjr1zCsicMWpAA== twice",
            "sent Bearer [redacted] twice",
        ),
        (
            "sent Bearer abc1=, then left",
            "sent Bearer [redacted], then left",
        ),
        ("no Bearer token given", "no Bearer token given"),
        (
            "jwt eyJhbGciOi.eyJzdWIi.SflK-x expired",
            "jwt [redacted] expired",
        ),
        (
            "GET /images?token=abc&size=5",
            "GET /images?token=[redacted]&size=5",
        ),
        (
            "Server=db;Password=x,y;Timeout=5",
            "Server=db;Password=[redacted];Timeout=5",
        ),
        ("password='a b' size=5", "password=[redacted] size=5"),
        (r#"{"pin":1234}"#, r#"{"pin":[redacted]"#),
        (
            r#"{\"clientSecret\":\"a b\",\"size\":5}"#,
            r#"{\"clientSecret\":[redacted],\"size\":5}"#,
        ),
    ] {
        let record = record_of(&config(), || debug!(detail = text, "m"));

        assert_eq!(record["detail"], expected);
    }
}

#[test]
fn every_secret_name_is_known_however_it_is_written() {
    for name in [
        "X-Api-Key",
        "apiKey",
        "api.key",
        "AWS_SECRET_ACCESS_KEY",
        "private_key",
        "session_id",
        "password_hash",
        "authorization",
        "Set-Cookie",
        "otp",
        "passphrase",
        "passwd",
        "Password",
        "pin",
        "DB_PWD",
        "clientSecret",
        "refresh_token",
    ] {
        let record = record_of(&config(), || {
            debug!(detail = format!("{name}=hunter2"), "m");
        });

        assert_eq!(record["detail"], format!("{name}=[redacted]"));
    }
}

#[test]
fn a_printed_struct_loses_its_secrets() {
    #[derive(Debug)]
    #[expect(dead_code, reason = "only printed")]
    struct Storage {
        password: &'static str,
        api_key: Option<&'static str>,
        private_key: Vec<u8>,
        retries: u32,
    }
    let storage = Storage {
        password: "\"hunter2",
        api_key: Some("hunter2"),
        private_key: vec![104, 117],
        retries: 3,
    };

    for text in [format!("{storage:?}"), format!("{storage:#?}")] {
        let record = record_of(&config(), || debug!(detail = text, "m"));

        let detail = record["detail"].as_str().expect("the detail is text");
        assert!(!detail.contains("hunter"), "{detail}");
        assert!(!detail.contains("104"), "{detail}");
        assert!(detail.contains("retries: 3"), "{detail}");
    }
}

#[test]
fn an_ordinary_text_stays_as_it_is() {
    for text in [
        "GET https://media.internal/images/5?size=large",
        "https://example.com/@user/images?by=a@example.com",
        "bearer authentication required",
        "max_tokens=5, token_count: 7",
        "the password was changed",
    ] {
        let record = record_of(&config(), || debug!(detail = text, "m"));

        assert_eq!(record["detail"], text);
    }
}

#[test]
fn no_way_into_a_record_goes_around_the_redaction() {
    #[derive(Debug, thiserror::Error)]
    #[error("connect to {0} failed")]
    struct StorageError(&'static str, #[source] io::Error);

    const URL: &str = "s3://app:hunter2@storage";
    let error = StorageError(URL, io::Error::other(format!("no route to {URL}")));
    let error: &dyn std::error::Error = &error;

    let output = output_of(&config(), || {
        let _request = context!(origin = URL, password = "hunter2").entered();
        error!("media.resize.failed", exception = error, "Resize failed");
        tracing::info!(target_url = %URL, "connecting to {URL}");
        tracing::info!(detail = ?Some(URL), "m");
    });

    assert_eq!(output.lines().count(), 3);
    assert!(output.contains("[redacted]storage"), "{output}");
    assert!(!output.contains("hunter2"), "{output}");
}
