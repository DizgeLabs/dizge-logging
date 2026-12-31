//! What a record says about an error.

use std::convert::Infallible;
use std::error::Error;
use std::io;

use dizge_logging::{ClassifiedError, error, exception_of, info};

use crate::common::{config, record_of};

#[derive(Debug, thiserror::Error)]
#[error("the storage did not answer")]
struct StorageError(#[source] io::Error);

#[derive(Debug, thiserror::Error)]
enum ResizeError {
    #[error("the format is not supported")]
    Unsupported,
    #[error("the resize did not complete")]
    Incomplete(#[source] StorageError),
}

impl ClassifiedError for ResizeError {
    fn error_type(&self) -> &'static str {
        match self {
            Self::Unsupported => "unsupported_format",
            Self::Incomplete(_) => "storage_unreachable",
        }
    }
}

#[test]
fn an_error_states_its_class_its_type_and_its_causes() {
    let refused = io::Error::other("connection refused");
    let error = ResizeError::Incomplete(StorageError(refused));

    let record = record_of(&config(), || {
        error!("media.resize.failed", exception = exception_of(&error), "m");
    });

    assert_eq!(record["error.type"], "storage_unreachable");
    assert_eq!(record["exception.type"], "unit::exception::ResizeError");
    assert_eq!(record["exception.message"], "the resize did not complete");
    assert_eq!(
        record["exception.stacktrace"],
        "the resize did not complete\n\
         caused by: the storage did not answer\n\
         caused by: connection refused"
    );
    assert_eq!(record.get("exception"), None);
}

#[test]
fn an_error_without_a_cause_has_no_stacktrace() {
    let record = record_of(&config(), || {
        info!(
            "media.resize.rejected",
            exception = exception_of(&ResizeError::Unsupported),
            "m"
        );
    });

    assert_eq!(record["error.type"], "unsupported_format");
    assert_eq!(record["exception.message"], "the format is not supported");
    assert_eq!(record.get("exception.stacktrace"), None);
}

#[test]
fn an_expected_outcome_needs_no_exception() {
    let record = record_of(&config(), || {
        info!("media.resize.rejected", error.type = "unsupported_format", "m");
    });

    assert_eq!(record["error.type"], "unsupported_format");
    assert_eq!(record.get("exception.message"), None);
}

#[test]
fn the_error_of_another_library_is_unclassified() {
    let error = StorageError(io::Error::other("connection refused"));

    let record = record_of(&config(), || {
        tracing::error!(error = &error as &dyn Error, "pool closed");
    });

    assert_eq!(record["error.type"], "_OTHER");
    assert_eq!(record["exception.message"], "the storage did not answer");
    assert_eq!(
        record["exception.stacktrace"],
        "the storage did not answer\ncaused by: connection refused"
    );
    assert_eq!(record.get("exception.type"), None);
    assert_eq!(record.get("error"), None);
}

#[test]
fn the_class_a_caller_writes_wins() {
    let error = io::Error::other("disk full");
    let error: &dyn Error = &error;

    let before = record_of(&config(), || {
        error!("media.thumbnail.failed", error.type = "disk_full", exception = error, "m");
    });
    let after = record_of(&config(), || {
        error!("media.thumbnail.failed", exception = error, error.type = "disk_full", "m");
    });

    assert_eq!(before["error.type"], "disk_full");
    assert_eq!(after["error.type"], "disk_full");
}

#[test]
fn another_subscriber_reads_the_message_of_the_error() {
    let exception = exception_of(&ResizeError::Unsupported);

    assert_eq!(exception.to_string(), "the format is not supported");
}

#[test]
fn work_that_cannot_fail_needs_no_error_of_its_own() {
    fn logged<T, E: ClassifiedError>(done: Result<T, E>) -> Result<T, Box<dyn Error>> {
        done.map_err(|failure| exception_of(&failure))
    }
    let stopped: Result<(), Infallible> = Ok(());

    assert!(logged(stopped).is_ok());
}
