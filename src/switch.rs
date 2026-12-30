use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use tracing::Metadata;
use tracing::callsite::rebuild_interest_cache;
use tracing::subscriber::Interest;
use tracing_subscriber::layer::{Context, Filter};

use crate::LogLevel;
use crate::record::level_of;

/// The libraries that describe each connection, frame or export below WARN.
const NOISY: &[&str] = &[
    "h2",
    "hyper",
    "hyper_util",
    "opentelemetry",
    "opentelemetry_http",
    "opentelemetry_otlp",
    "opentelemetry_sdk",
    "reqwest",
    "rustls",
    "tonic",
    "tower",
    "tower_http",
];

/// Changes the level of the running process. A clone changes the same level.
#[derive(Clone, Debug)]
pub struct LevelSwitch(Arc<RwLock<Levels>>);

#[derive(Debug)]
struct Levels {
    process: LogLevel,
    libraries: HashMap<String, LogLevel>,
}

impl LevelSwitch {
    pub(crate) fn new(level: LogLevel) -> Self {
        Self(Arc::new(RwLock::new(Levels {
            process: level,
            libraries: HashMap::new(),
        })))
    }

    /// The network and telemetry libraries stay at WARN: `set_library` opens one of them.
    pub fn set(&self, level: LogLevel) {
        self.change(|levels| levels.process = level);
    }

    /// Gives one library a level of its own: `level.set_library("sqlx", LogLevel::Warn)`.
    pub fn set_library(&self, library: &str, level: LogLevel) {
        self.change(|levels| {
            levels.libraries.insert(library_of(library), level);
        });
    }

    fn change(&self, change: impl FnOnce(&mut Levels)) {
        change(&mut self.0.write().unwrap_or_else(PoisonError::into_inner));
        // `tracing` remembers the answer of `callsite_enabled` until it is told to ask again.
        rebuild_interest_cache();
    }

    pub(crate) fn allows(&self, metadata: &Metadata<'_>) -> bool {
        // A record finds its context through every span around it.
        metadata.is_span() || {
            let levels = self.0.read().unwrap_or_else(PoisonError::into_inner);
            level_of(*metadata.level()) >= levels.of(metadata.target())
        }
    }
}

impl Levels {
    fn of(&self, target: &str) -> LogLevel {
        let library = library_of(target);
        match self.libraries.get(&library) {
            Some(level) => *level,
            None if NOISY.contains(&library.as_str()) => self.process.max(LogLevel::Warn),
            None => self.process,
        }
    }
}

impl<S> Filter<S> for LevelSwitch {
    fn enabled(&self, metadata: &Metadata<'_>, _: &Context<'_, S>) -> bool {
        self.allows(metadata)
    }

    fn callsite_enabled(&self, metadata: &'static Metadata<'static>) -> Interest {
        if self.allows(metadata) {
            // With `always`, the answer to an `enabled!` before it would count for this one too.
            Interest::sometimes()
        } else {
            Interest::never()
        }
    }
}

/// `hyper_util` of `hyper_util::client` and of the package name `hyper-util`.
pub(crate) fn library_of(target: &str) -> String {
    let library = target
        .split_once("::")
        .map_or(target, |(library, _)| library);
    library.replace('-', "_")
}
