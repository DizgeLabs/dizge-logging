//! A record names the active OpenTelemetry span.

use dizge_logging::debug;
use opentelemetry::Context;
use opentelemetry::trace::{SpanContext, SpanId, TraceContextExt, TraceFlags, TraceId, TraceState};
use serde_json::Value;

use crate::common::{config, output_of, record_of};

#[test]
fn a_record_names_the_active_span_of_a_trace_that_is_not_kept() {
    let span = SpanContext::new(
        TraceId::from(0x0af7_6519_16cd_43dd_8448_eb21_1c80_319c),
        SpanId::from(0x00f0_67aa_0ba9_02b7),
        TraceFlags::NOT_SAMPLED,
        true,
        TraceState::default(),
    );
    let _active = Context::new().with_remote_span_context(span).attach();

    let record = record_of(&config(), || debug!("m"));

    assert_eq!(record["trace_id"], "0af7651916cd43dd8448eb211c80319c");
    assert_eq!(record["span_id"], "00f067aa0ba902b7");
}

#[test]
fn a_record_outside_a_span_names_none() {
    let record = record_of(&config(), || debug!("m"));

    assert_eq!(record["trace_id"], Value::Null);
    assert_eq!(record["span_id"], Value::Null);
}

#[test]
fn a_warning_about_the_active_span_is_a_record_too() {
    let output = output_of(&config(), || {
        // OpenTelemetry refuses the last one, and says so while it changes the active span.
        let active = (0..=u16::MAX).map(|_| Context::current().attach());
        drop(active.collect::<Vec<_>>());
    });

    assert!(output.contains("Context.AttachFailed"), "{output}");
}
