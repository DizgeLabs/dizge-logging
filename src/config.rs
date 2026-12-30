use std::io;

use tracing_subscriber::layer::SubscriberExt;

use crate::{JsonLayer, LevelSwitch, LogLevel, panic_hook};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Development,
    Test,
    Staging,
    Production,
}

impl Environment {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Test => "test",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }
}

#[derive(Clone, Debug)]
pub struct LoggingConfig {
    pub service_name: String,
    pub service_version: String,
    pub environment: Environment,
    pub level: LogLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the logging of this process is already configured")]
pub struct AlreadyConfigured;

/// Writes the records of this process, its panics included, to stdout. Called once, at boot.
pub fn configure(config: &LoggingConfig) -> Result<LevelSwitch, AlreadyConfigured> {
    let layer = JsonLayer::new(config, io::stdout());
    let level = layer.level_switch();
    tracing::subscriber::set_global_default(tracing_subscriber::registry().with(layer))
        .map_err(|_| AlreadyConfigured)?;
    panic_hook::install();
    Ok(level)
}
