//! Structured JSON logging for Rust services.

mod config;
mod context;
mod event;
mod exception;
mod layer;
mod level;
mod line;
mod macros;
mod panic_hook;
mod record;
mod redaction;
mod switch;
mod trace;

pub use config::{AlreadyConfigured, Environment, LoggingConfig, configure, configure_with};
pub use context::correlation_id_of;
pub use exception::{ClassifiedError, exception_of};
pub use layer::{JsonLayer, json_layer};
pub use level::{InvalidLogLevel, LogLevel};
pub use switch::LevelSwitch;
pub use tracing::Instrument;

#[doc(hidden)]
pub mod _private {
    pub use crate::context::{CONTEXT, context_span};
    pub use crate::event::{event_name, fixed_message};
    pub use tracing;
}
