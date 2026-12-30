//! The records of libraries that write through the `log` crate instead of `tracing`.

use tracing_log::log::{LevelFilter, Log, Metadata, Record, set_boxed_logger, set_max_level};
use tracing_log::{AsTrace, format_trace};

use crate::switch::library_of;
use crate::{AlreadyConfigured, LevelSwitch};

/// Redaction runs on these: a record of theirs would wait for the record it interrupts.
const UNHEARD: &[&str] = &["aho_corasick", "memchr", "regex_automata"];

struct Bridge(LevelSwitch);

impl Log for Bridge {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        // `LogTracer` asks the subscriber instead, which then drops the next span or record.
        self.0.allows(&metadata.as_trace())
            && !UNHEARD.contains(&library_of(metadata.target()).as_str())
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            let _ = format_trace(record);
        }
    }

    fn flush(&self) {}
}

pub(crate) fn install(level: LevelSwitch) -> Result<(), AlreadyConfigured> {
    set_boxed_logger(Box::new(Bridge(level))).map_err(|_| AlreadyConfigured)?;
    set_max_level(LevelFilter::Trace);
    Ok(())
}
