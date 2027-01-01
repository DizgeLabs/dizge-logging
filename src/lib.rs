#![doc = include_str!("../README.md")]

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
pub use context::{correlation_id_of, current_correlation_id, service};
pub use exception::{ClassifiedError, exception_of};
pub use layer::{JsonLayer, json_layer};
pub use level::{InvalidLogLevel, LogLevel};
#[cfg(feature = "http")]
pub use propagation::outgoing_headers;
#[cfg(feature = "axum")]
pub use request::{failure_response, log_request};
pub use switch::LevelSwitch;
pub use tracing::Instrument;

// Compiles the examples of the pages as doc tests.
#[cfg(all(doctest, feature = "axum"))]
mod pages {
    #[doc = include_str!("../docs/log-an-error.md")]
    struct LogAnError;
    #[doc = include_str!("../docs/follow-a-request.md")]
    struct FollowARequest;
    #[doc = include_str!("../docs/log-http-requests.md")]
    struct LogHttpRequests;
    #[doc = include_str!("../docs/several-services-in-one-program.md")]
    struct SeveralServices;
    #[doc = include_str!("../docs/change-the-level.md")]
    struct ChangeTheLevel;
    #[doc = include_str!("../docs/what-is-masked.md")]
    struct WhatIsMasked;
    #[doc = include_str!("../docs/send-spans-to-opentelemetry.md")]
    struct SendSpans;
    #[doc = include_str!("../docs/fields-of-a-record.md")]
    struct FieldsOfARecord;
}

#[doc(hidden)]
pub mod _private {
    pub use crate::context::{CONTEXT, context_span};
    pub use crate::event::{event_name, fixed_message};
    pub use tracing;
}
