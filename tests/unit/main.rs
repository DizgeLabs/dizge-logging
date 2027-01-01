//! Tests without I/O.

mod common;
mod context;
mod event;
mod exception;
mod level;
mod line;
#[cfg(feature = "http")]
mod propagation;
mod record;
mod redaction;
#[cfg(feature = "axum")]
mod request;
mod service;
mod switch;
mod trace;
