//! What a record says about an error.

use std::any::type_name;
use std::convert::Infallible;
use std::error::Error;

/// An error that names its own class: `unsupported_format`, `timeout`. Few values, never free text.
pub trait ClassifiedError: Error + 'static {
    /// The name of the class, written as `error.type`.
    fn error_type(&self) -> &'static str;
}

/// For work that cannot fail.
// It is no help for an error without a class, so the compiler does not suggest it.
#[diagnostic::do_not_recommend]
impl ClassifiedError for Infallible {
    fn error_type(&self) -> &'static str {
        match *self {}
    }
}

#[derive(Clone, Debug, thiserror::Error)]
#[error("{message}")]
pub(crate) struct Exception {
    pub(crate) error_type: &'static str,
    pub(crate) type_name: Option<&'static str>,
    pub(crate) message: String,
    pub(crate) chain: Option<String>,
}

impl Exception {
    pub(crate) fn classified<E: ClassifiedError>(error: &E) -> Self {
        Self {
            error_type: error.error_type(),
            type_name: Some(type_name::<E>()),
            ..Self::unclassified(error)
        }
    }

    pub(crate) fn unclassified(error: &(dyn Error + 'static)) -> Self {
        Self {
            error_type: "_OTHER",
            type_name: None,
            message: error.to_string(),
            chain: chain_of(error),
        }
    }
}

/// `error!("media.resize.failed", exception = exception_of(&error), "Resize failed")`
#[must_use]
pub fn exception_of<E: ClassifiedError>(error: &E) -> Box<dyn Error> {
    Box::new(Exception::classified(error))
}

fn chain_of(error: &(dyn Error + 'static)) -> Option<String> {
    let mut messages = vec![error.to_string()];
    let mut cause = error.source();
    while let Some(error) = cause {
        messages.push(error.to_string());
        cause = error.source();
    }
    (messages.len() > 1).then(|| messages.join("\ncaused by: "))
}
