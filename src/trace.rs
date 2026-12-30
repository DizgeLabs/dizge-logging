//! The OpenTelemetry span that a record was written in.

use opentelemetry::Context;
use opentelemetry::trace::{SpanContext, TraceContextExt};
use tracing::Metadata;

pub(crate) fn active_span(metadata: &Metadata<'_>) -> Option<SpanContext> {
    // OpenTelemetry logs while it changes the active span; reading the span then panics.
    if metadata.target() == "opentelemetry" {
        return None;
    }
    let span = Context::map_current(|context| context.span().span_context().clone());
    span.is_valid().then_some(span)
}
