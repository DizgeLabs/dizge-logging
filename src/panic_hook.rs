//! A panic writes a record, not plain text on stderr.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::panic::{Location, PanicHookInfo, set_hook};

use crate::error;

pub(crate) fn install() {
    set_hook(Box::new(log));
}

fn log(panic: &PanicHookInfo<'_>) {
    // Captured only when the environment asks for it: RUST_BACKTRACE=1.
    let backtrace = Backtrace::capture();
    let captured = backtrace.status() == BacktraceStatus::Captured;

    error!(
        "process.thread.panicked",
        error.type = "panic",
        exception.message = panic.payload_as_str().unwrap_or("a panic without a text"),
        exception.stacktrace = captured.then(|| backtrace.to_string()),
        code.file.path = panic.location().map(Location::file),
        code.line.number = panic.location().map(Location::line),
        "A thread panicked"
    );
}
