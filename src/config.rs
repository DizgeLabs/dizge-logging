use std::io::{self, IsTerminal};

use tracing::dispatcher::get_default;
use tracing::subscriber::{NoSubscriber, set_global_default};
use tracing::{Dispatch, Subscriber};
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{Layer, Registry, registry};

use crate::console::readable;
use crate::context::CONTEXT;
use crate::{LevelSwitch, LogLevel, json_layer, log_crate, panic_hook};

/// Where the service runs. Every record names it.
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

/// What every record says about the service, and the level it starts with.
#[derive(Clone, Debug)]
pub struct LoggingConfig {
    pub service_name: String,
    pub service_version: String,
    pub environment: Environment,
    pub level: LogLevel,
}

/// `configure` was called before, or something else has set up logging in this process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the logging of this process is already configured")]
pub struct AlreadyConfigured;

/// Writes the records of this process to stdout, its panics and those of libraries that use the
/// `log` crate included. Called once, at boot.
///
/// In `Environment::Development` a terminal shows readable lines; everything else receives JSON.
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
    // Asked first: the logger of the `log` crate, once installed, cannot be taken back.
    if !get_default(Dispatch::is::<NoSubscriber>) {
        return Err(AlreadyConfigured);
    }

    let mut layer = json_layer(config, io::stdout());
    if config.environment == Environment::Development && io::stdout().is_terminal() {
        layer.inner_mut().format = readable;
    }
    let level = layer.filter().clone();
    log_crate::install(level.clone())?;
    set_global_default(subscriber.with(layer)).map_err(|_| AlreadyConfigured)?;
    panic_hook::install();
    Ok(level)
}
