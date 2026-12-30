# Send spans to OpenTelemetry

A record says that something happened. It does not show how long the steps of a request took, or which
service was the slow one. For that, there are *spans*: a span is one step of the work, such as reading a
file, with its start and its end. All the spans of one request together are a *trace*.

OpenTelemetry is a widely used standard for collecting them, and many tools can draw a trace as a
timeline. This page shows how to send spans there, and how your records then point to the right place in
the timeline. If you do not use such a tool, you do not need this page.

## Set it up

```bash
cargo add tracing tracing-opentelemetry@0.34 opentelemetry@0.33 opentelemetry_sdk@0.33
```

Keep to these versions. With another version of `opentelemetry` your code compiles, but the records do not
find their span.

Use `configure_with` instead of `configure`. It takes the part that collects the spans as a second
argument:

```rust
use std::error::Error;

use dizge_logging::{Environment, LogLevel, LoggingConfig, configure_with, info};
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::info_span;

fn main() -> Result<(), Box<dyn Error>> {
    let provider = SdkTracerProvider::builder().build();
    let spans = tracing_opentelemetry::layer().with_tracer(provider.tracer("media-service"));
    configure_with(
        &LoggingConfig {
            service_name: "media-service".into(),
            service_version: "1.2.0".into(),
            environment: Environment::Production,
            level: LogLevel::from_env()?,
        },
        spans,
    )?;

    info_span!("request").in_scope(|| {
        info!("media.image.received", "Image received");
        info_span!("resize").in_scope(|| info!("media.image.resized", "Image resized"));
    });

    provider.shutdown()?;
    Ok(())
}
```

This example collects the spans but sends them nowhere. To send them, add an exporter to
`SdkTracerProvider::builder()`; the crate `opentelemetry-otlp` has one that most tools understand.
`shutdown` sends the last spans before the process ends.

## What your records gain

```json
{"message": "Image received", "trace_id": "c4c06d5ee08318f721eeaf717b8ab530", "span_id": "0b159523a73221cd"}
{"message": "Image resized", "trace_id": "c4c06d5ee08318f721eeaf717b8ab530", "span_id": "6d41f6f3c4a156ad"}
```

`trace_id` is the number of the whole trace, so it is the same in both records. `span_id` is the number of
the step in which the record was written. Search for the `trace_id` in your tracing tool to see the
timeline, or in the log to see the records.

A record that is written outside of any span has neither field.

## Across services

For one trace to go through several services, each one has to tell the next which trace it belongs to.
Turn this on once, before `configure_with`:

```rust
use opentelemetry::global::set_text_map_propagator;
use opentelemetry_sdk::propagation::TraceContextPropagator;

set_text_map_propagator(TraceContextPropagator::new());
```

From then on, `outgoing_headers` also returns the header `traceparent`, which carries the number of the
trace, and `log_request` reads it from each request. Both services then write the same `trace_id`.

## How is this different from the correlation id?

The [correlation id](follow-a-request.md) needs nothing but this library, and you decide what it stands
for. A job that runs for a day and sends hundreds of requests can keep one correlation id, while each of
those requests has a trace of its own. The `trace_id` belongs to OpenTelemetry, and leads you to the
timeline.

## Good to know

- **The fields of a span are not masked.** Only records are. Do not write a secret into a span.
- The level has no influence on spans. At `ERROR`, all of them are still sent.
- Records are not sent to OpenTelemetry. They go to the standard output, as always.
- The fields of `context!` are only for records, and do not appear in the timeline.
