use std::io::Write;
use std::sync::{Mutex, PoisonError};

use serde_json::{Map, Value};
use tracing::span::{Attributes, Id};
use tracing::{Event, Metadata, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::{LookupSpan, Scope};

use crate::context::CONTEXT;
use crate::record::{Fields, identity_of, level_of, record_of};
use crate::{LevelSwitch, LoggingConfig};

#[derive(Debug)]
pub struct JsonLayer<W> {
    level: LevelSwitch,
    identity: Map<String, Value>,
    output: Mutex<W>,
}

impl<W> JsonLayer<W> {
    pub fn new(config: &LoggingConfig, output: W) -> Self {
        Self {
            level: LevelSwitch::new(config.level),
            identity: identity_of(config),
            output: Mutex::new(output),
        }
    }

    pub fn level_switch(&self) -> LevelSwitch {
        self.level.clone()
    }
}

impl<S, W> Layer<S> for JsonLayer<W>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    W: Write + 'static,
{
    fn enabled(&self, metadata: &Metadata<'_>, _: Context<'_, S>) -> bool {
        self.level.allows(level_of(*metadata.level()))
    }

    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, spans: Context<'_, S>) {
        if attributes.metadata().target() != CONTEXT {
            return;
        }
        if let Some(span) = spans.span(id) {
            span.extensions_mut().replace(Fields::of_span(attributes));
        }
    }

    fn on_event(&self, event: &Event<'_>, spans: Context<'_, S>) {
        let mut context = Fields::default();
        for span in spans
            .event_scope(event)
            .into_iter()
            .flat_map(Scope::from_root)
        {
            if let Some(fields) = span.extensions().get::<Fields>() {
                context.extend(fields);
            }
        }
        let line = format!("{}\n", record_of(event, context, &self.identity));
        let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = output.write_all(line.as_bytes());
    }
}
