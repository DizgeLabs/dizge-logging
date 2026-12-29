//! The events `tracing` receives from the macros.

use std::fmt::Debug;
use std::panic::catch_unwind;
use std::sync::mpsc::{Sender, channel};

use dizge_logging::_private::event_name;
use dizge_logging::{debug, error, info, trace, warn};
use tracing::field::Field;
use tracing::level_filters::LevelFilter;
use tracing::{Event, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::{Context, SubscriberExt};

/// Sends each event as one line: level, event name, fields.
struct Events(Sender<String>);

impl<S: Subscriber> Layer<S> for Events {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let metadata = event.metadata();
        let mut parts = vec![metadata.level().to_string()];
        // The name `tracing` gives a nameless event: "event src/main.rs:12".
        if !metadata.name().starts_with("event ") {
            parts.push(metadata.name().to_owned());
        }
        event.record(&mut |field: &Field, value: &dyn Debug| {
            parts.push(format!("{field}={value:?}"));
        });
        self.0.send(parts.join(" ")).expect("the test still reads");
    }
}

fn events_of(level: LevelFilter, log: impl FnOnce()) -> Vec<String> {
    let (sender, receiver) = channel();
    let subscriber = tracing_subscriber::registry()
        .with(Events(sender))
        .with(level);
    tracing::subscriber::with_default(subscriber, log);
    receiver.try_iter().collect()
}

#[test]
fn each_macro_logs_at_its_level() {
    let events = events_of(LevelFilter::TRACE, || {
        error!("media.resize.failed", "m");
        warn!("media.resize.delayed", "m");
        info!("media.image.resized", "m");
        debug!("media.storage.selected", "m");
        trace!("media.storage.probed", "m");
    });

    assert_eq!(
        events,
        [
            r#"ERROR media.resize.failed message="m""#,
            r#"WARN media.resize.delayed message="m""#,
            r#"INFO media.image.resized message="m""#,
            r#"DEBUG media.storage.selected message="m""#,
            r#"TRACE media.storage.probed message="m""#,
        ]
    );
}

#[test]
fn a_field_keeps_its_dotted_name_and_its_type() {
    let image_id = String::from("104233");

    let events = events_of(LevelFilter::INFO, || {
        info!(
            "media.upload.rejected",
            image.id = image_id,
            error.type = "unsupported_format",
            duration_ms = 842,
            retried = false,
            "Upload rejected",
        );
    });

    assert_eq!(
        events,
        [concat!(
            r#"INFO media.upload.rejected message="Upload rejected" "#,
            r#"image.id="104233" error.type="unsupported_format" duration_ms=842 retried=false"#,
        )]
    );
}

#[test]
fn a_field_without_a_value_is_left_out() {
    let events = events_of(LevelFilter::INFO, || {
        info!(
            "media.image.resized",
            tenant.id = None::<&str>,
            user.id = Some("7"),
            "m"
        );
    });

    assert_eq!(
        events,
        [r#"INFO media.image.resized message="m" user.id="7""#]
    );
}

#[test]
fn debug_and_trace_need_no_event_name() {
    let events = events_of(LevelFilter::TRACE, || {
        debug!("Storage selected");
        trace!(attempt = 2, "Storage probed");
    });

    assert_eq!(
        events,
        [
            r#"DEBUG message="Storage selected""#,
            r#"TRACE message="Storage probed" attempt=2"#
        ]
    );
}

#[test]
fn a_level_that_is_off_costs_no_work() {
    let mut computed = false;

    events_of(LevelFilter::INFO, || {
        debug!(
            total = {
                computed = true;
                1
            },
            "Totals computed"
        );
    });

    assert!(!computed);
}

#[test]
fn a_name_of_three_lowercase_parts_is_an_event_name() {
    for name in ["media.image.resized", "http2.tls_1.a", "a.b.c_"] {
        assert_eq!(event_name(name), name);
    }
}

#[test]
fn any_other_name_is_refused() {
    for name in [
        "",
        "media",
        "media.resized",
        "media.image.resized.twice",
        "Media.image.resized",
        "media.image-resized.now",
        "media..resized",
        ".image.resized",
        "media.image.",
        "media.2image.resized",
        "media._image.resized",
        "öğe.image.resized",
    ] {
        assert!(catch_unwind(|| event_name(name)).is_err(), "{name:?}");
    }
}
