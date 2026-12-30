use std::io;

use tracing::Subscriber;
use tracing::subscriber::set_global_default;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{Layer, Registry, registry};

use crate::context::CONTEXT;
use crate::{LevelSwitch, LogLevel, json_layer, panic_hook};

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
    install(config, registry())
}

/// `configure`, and `spans` receives the spans of this process: a `tracing_opentelemetry` layer.
///
/// `spans` receives no event, because only a record is redacted.
pub fn configure_with(
    config: &LoggingConfig,
    spans: impl Layer<Registry> + Send + Sync,
) -> Result<LevelSwitch, AlreadyConfigured> {
    let spans = spans.with_filter(filter_fn(|metadata| {
        metadata.is_span() && metadata.target() != CONTEXT
    }));
    install(config, registry().with(spans))
}

fn install<S>(config: &LoggingConfig, subscriber: S) -> Result<LevelSwitch, AlreadyConfigured>
where
    S: Subscriber + for<'a> LookupSpan<'a> + Send + Sync,
{
    let layer = json_layer(config, io::stdout());
    let level = layer.filter().clone();
    set_global_default(subscriber.with(layer)).map_err(|_| AlreadyConfigured)?;
    panic_hook::install();
    Ok(level)
}
