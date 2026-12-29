//! Structured JSON logging for Rust services.

mod config;
mod event;
mod exception;
mod layer;
mod level;
mod macros;
mod record;

pub use config::{AlreadyConfigured, Environment, LoggingConfig, configure};
pub use exception::{ClassifiedError, exception_of};
pub use layer::JsonLayer;
pub use level::{InvalidLogLevel, LogLevel};

#[doc(hidden)]
pub mod _private {
    pub use crate::event::{event_name, fixed_message};
    pub use tracing;
}

#[cfg(doctest)]
#[doc = include_str!("../tests/unit/refused.md")]
mod refused {}
