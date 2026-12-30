use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use tracing::callsite::rebuild_interest_cache;

use crate::LogLevel;

/// Changes the level of the running process. A clone changes the same level.
#[derive(Clone, Debug)]
pub struct LevelSwitch(Arc<AtomicU8>);

impl LevelSwitch {
    pub(crate) fn new(level: LogLevel) -> Self {
        Self(Arc::new(AtomicU8::new(level.severity_number())))
    }

    pub fn set(&self, level: LogLevel) {
        self.0.store(level.severity_number(), Ordering::Relaxed);
        // `tracing` remembers the answer of `enabled` for each call until it is told to ask again.
        rebuild_interest_cache();
    }

    pub(crate) fn allows(&self, level: LogLevel) -> bool {
        level.severity_number() >= self.0.load(Ordering::Relaxed)
    }
}
