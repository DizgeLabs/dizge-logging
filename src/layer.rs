use std::io::{self, Write};
use std::sync::{Mutex, PoisonError};

use serde_json::{Map, Value, json};
use tracing::span::{Attributes, Id};
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::Filtered;
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::{LookupSpan, Scope};

use crate::context::{CONTEXT, SERVICE};
use crate::line::{self, Format, line_of};
use crate::record::{Fields, ServiceName, identity_of, record_of};
use crate::{LevelSwitch, LoggingConfig};

/// Writes each event of `tracing` as a record. Made by `json_layer`.
#[derive(Debug)]
pub struct JsonLayer<W> {
    identity: Map<String, Value>,
    output: Mutex<W>,
    pub(crate) format: Format,
}

impl<S, W> Layer<S> for JsonLayer<W>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    W: Write + 'static,
{
    fn on_new_span(&self, attributes: &Attributes<'_>, id: &Id, spans: Context<'_, S>) {
        if attributes.metadata().target() != CONTEXT {
            return;
        }
        let Some(span) = spans.span(id) else {
            return;
        };
        let fields = Fields::of_span(attributes);
        if attributes.metadata().name() != SERVICE {
            span.extensions_mut().replace(fields);
        } else if let Some(name) = fields.text("service.name") {
            span.extensions_mut().replace(ServiceName(name.into()));
        }
    }

    fn on_event(&self, event: &Event<'_>, spans: Context<'_, S>) {
        let mut context = Fields::default();
        let mut identity = self.identity.clone();
        for span in spans
            .event_scope(event)
            .into_iter()
            .flat_map(Scope::from_root)
        {
            let extensions = span.extensions();
            if let Some(fields) = extensions.get::<Fields>() {
                context.extend(fields);
            }
            if let Some(ServiceName(name)) = extensions.get() {
                identity.insert("service.name".into(), json!(name));
            }
        }
        let record = record_of(event, context, identity);
        let line = line_of(record, &self.identity, self.format);
        let mut output = self.output.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(error) = output.write_all(line.as_bytes()) {
            let _ = write!(
                io::stderr(),
                "a record did not reach stdout: {error}\n{line}"
            );
        }
    }
}

/// Writes records to `output`. The filter of the layer is the switch of its level.
pub fn json_layer<S, W>(config: &LoggingConfig, output: W) -> Filtered<JsonLayer<W>, LevelSwitch, S>
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    W: Write + 'static,
{
    let layer = JsonLayer {
        identity: identity_of(config),
        format: line::json,
        output: Mutex::new(output),
    };
    layer.with_filter(LevelSwitch::new(config.level))
}
