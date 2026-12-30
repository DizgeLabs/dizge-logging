use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use tracing::Metadata;
use tracing::callsite::rebuild_interest_cache;
use tracing::subscriber::Interest;
use tracing_subscriber::layer::{Context, Filter};

use crate::LogLevel;
use crate::context::CONTEXT;
use crate::record::level_of;

/// Changes the level of the running process. A clone changes the same level.
#[derive(Clone, Debug)]
pub struct LevelSwitch(Arc<AtomicU8>);

impl LevelSwitch {
    pub(crate) fn new(level: LogLevel) -> Self {
        Self(Arc::new(AtomicU8::new(level.severity_number())))
    }

    pub fn set(&self, level: LogLevel) {
        self.0.store(level.severity_number(), Ordering::Relaxed);
        // `tracing` remembers the answer of `callsite_enabled` until it is told to ask again.
        rebuild_interest_cache();
    }

    fn allows(&self, metadata: &Metadata<'_>) -> bool {
        if metadata.is_span() {
            return metadata.target() == CONTEXT;
        }
        level_of(*metadata.level()).severity_number() >= self.0.load(Ordering::Relaxed)
    }
}

impl<S> Filter<S> for LevelSwitch {
    fn enabled(&self, metadata: &Metadata<'_>, _: &Context<'_, S>) -> bool {
        self.allows(metadata)
    }

    fn callsite_enabled(&self, metadata: &'static Metadata<'static>) -> Interest {
        if self.allows(metadata) {
            Interest::always()
        } else {
            Interest::never()
        }
    }
}
