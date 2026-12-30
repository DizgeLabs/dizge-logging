//! Structured JSON logging for Rust services.

mod config;
mod console;
mod context;
mod event;
mod exception;
mod layer;
mod level;
mod line;
mod log_crate;
mod macros;
mod panic_hook;
#[cfg(feature = "http")]
mod propagation;
mod record;
mod redaction;
#[cfg(feature = "axum")]
mod request;
mod switch;
mod trace;

pub use config::{AlreadyConfigured, Environment, LoggingConfig, configure, configure_with};
pub use context::{correlation_id_of, current_correlation_id};
pub use exception::{ClassifiedError, exception_of};
pub use layer::{JsonLayer, json_layer};
pub use level::{InvalidLogLevel, LogLevel};
#[cfg(feature = "http")]
pub use propagation::outgoing_headers;
#[cfg(feature = "axum")]
pub use request::{failure_response, log_request};
pub use switch::LevelSwitch;
pub use tracing::Instrument;

// Runs the example of the README as a doc test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

#[doc(hidden)]
pub mod _private {
    pub use crate::context::{CONTEXT, context_span};
    pub use crate::event::{event_name, fixed_message};
    pub use tracing;
}
