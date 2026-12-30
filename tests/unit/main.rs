//! Tests without I/O.

mod common;
mod context;
mod event;
mod exception;
mod level;
mod line;
mod record;
mod redaction;
#[cfg(feature = "axum")]
mod request;
mod switch;
mod trace;
