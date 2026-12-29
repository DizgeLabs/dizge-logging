//! Fields that every record of a request carries.

use tracing::Span;
use uuid::Uuid;

/// The target of the spans that `context!` opens; the spans of other libraries stay out of a record.
pub const CONTEXT: &str = "dizge_logging::context";

#[must_use = "a context reaches no record until it is entered or instrumented"]
pub fn context_span(span: Span) -> Span {
    span
}

#[must_use]
pub fn correlation_id_of(incoming: Option<&str>) -> String {
    incoming
        .and_then(|id| Uuid::try_parse(id).ok())
        .unwrap_or_else(Uuid::now_v7)
        .to_string()
}
