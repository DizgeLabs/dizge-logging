//! Fields that every record of a request carries.

use tracing::dispatcher::get_default;
use tracing::{Span, error_span};
use tracing_subscriber::Registry;
use tracing_subscriber::registry::LookupSpan;
use uuid::Uuid;

use crate::record::Fields;

/// The target of the spans that `context!` opens; the spans of other libraries stay out of a record.
pub const CONTEXT: &str = "dizge_logging::context";

/// The name of the span that `service` opens. The one of `context!` is called `context`.
pub(crate) const SERVICE: &str = "service";

#[must_use = "a context reaches no record until it is entered or instrumented"]
pub fn context_span(span: Span) -> Span {
    span
}

/// The records written inside it have this `service.name`, not the one of `LoggingConfig`. For a
/// program that runs several services: `images.run().instrument(service("images"))`.
#[must_use = "a service names no record until it is entered or instrumented"]
pub fn service(name: &str) -> Span {
    // The highest level, so that no configured level turns it off.
    error_span!(target: CONTEXT, SERVICE, service.name = name)
}

/// The id that came with a request if it is a UUID, otherwise a new one.
#[must_use]
pub fn correlation_id_of(incoming: Option<&str>) -> String {
    incoming
        .and_then(|id| Uuid::try_parse(id).ok())
        .unwrap_or_else(Uuid::now_v7)
        .to_string()
}

/// The `correlation_id` of the `context!` that the caller runs in.
#[must_use]
pub fn current_correlation_id() -> Option<String> {
    get_default(|dispatch| {
        let spans = dispatch.downcast_ref::<Registry>()?;
        let span = spans.span(dispatch.current_span().id()?)?;
        span.scope().find_map(|span| {
            let extensions = span.extensions();
            let id = extensions.get::<Fields>()?.text("correlation_id")?;
            Some(id.to_owned())
        })
    })
}
