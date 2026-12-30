//! The fields that every record of a request carries.

use dizge_logging::{
    Instrument, LogLevel, LoggingConfig, context, correlation_id_of, current_correlation_id, debug,
    error,
};
use tokio::task::yield_now;
use tracing::info_span;
use uuid::Uuid;

use crate::common::{config, output_of, record_of, records_of, run};

const ID: &str = "01a2c406-60b2-72cb-86dd-a1b8642a7d35";

#[test]
fn a_record_carries_the_context_it_is_written_in() {
    let records = records_of(|| {
        let request = context!(correlation_id = ID, user.id = 7).entered();
        debug!("inside");
        drop(request);
        debug!("outside");
    });

    assert_eq!(records[0]["correlation_id"], ID);
    assert_eq!(records[0]["user.id"], 7);
    assert_eq!(records[1].get("correlation_id"), None);
}

#[test]
fn an_inner_context_adds_to_the_outer_one_until_it_ends() {
    let records = records_of(|| {
        let _request = context!(correlation_id = ID, image.id = "1").entered();
        let step = context!(image.id = "2", attempt = 3).entered();
        debug!("inner");
        drop(step);
        debug!("outer");
    });

    assert_eq!(records[0]["correlation_id"], ID);
    assert_eq!(records[0]["image.id"], "2");
    assert_eq!(records[0]["attempt"], 3);
    assert_eq!(records[1]["image.id"], "1");
    assert_eq!(records[1].get("attempt"), None);
}

#[test]
fn a_field_of_the_record_wins_over_the_context() {
    let record = record_of(&config(), || {
        let _request = context!(image.id = "1").entered();
        debug!(image.id = "2", "m");
    });

    assert_eq!(record["image.id"], "2");
}

#[test]
fn a_context_replaces_no_field_of_the_library() {
    let record = record_of(&config(), || {
        let _request = context!(service.name = "another-service").entered();
        debug!("m");
    });

    assert_eq!(record["service.name"], "media-service");
}

#[test]
fn no_level_turns_a_context_off() {
    let config = LoggingConfig {
        level: LogLevel::Error,
        ..config()
    };

    let record = record_of(&config, || {
        let _request = context!(correlation_id = ID).entered();
        error!("media.resize.failed", "m");
    });

    assert_eq!(record["correlation_id"], ID);
}

#[test]
fn the_span_of_another_library_stays_out() {
    let record = record_of(&config(), || {
        let _request = context!(correlation_id = ID).entered();
        let _call = tracing::error_span!("request", uri = "/images?token=abc").entered();
        debug!("m");
    });

    assert_eq!(record["correlation_id"], ID);
    assert_eq!(record.get("uri"), None);
}

#[test]
fn requests_that_take_turns_keep_their_own_context() {
    async fn request(image: &str) {
        debug!(image.id = image, "started");
        yield_now().await;
        debug!(image.id = image, "finished");
    }

    let records = records_of(|| {
        run(async {
            tokio::join!(
                request("1").instrument(context!(correlation_id = "of 1")),
                request("2").instrument(context!(correlation_id = "of 2")),
            );
        });
    });

    let messages: Vec<_> = records.iter().map(|record| &record["message"]).collect();
    assert_eq!(messages, ["started", "started", "finished", "finished"]);
    for record in records {
        let image = record["image.id"].as_str().expect("the id is text");
        assert_eq!(record["correlation_id"], format!("of {image}"));
    }
}

#[test]
fn a_spawned_task_carries_only_the_context_it_is_handed() {
    let records = records_of(|| {
        run(async {
            let request = context!(correlation_id = ID).entered();
            let alone = tokio::spawn(async { debug!("m") });
            let handed = tokio::spawn(async { debug!("m") }.in_current_span());
            drop(request);
            alone.await.expect("the task ends");
            handed.await.expect("the task ends");
        });
    });

    assert_eq!(records[0].get("correlation_id"), None);
    assert_eq!(records[1]["correlation_id"], ID);
}

#[test]
fn a_spawned_task_with_a_span_of_its_own_carries_the_context_around_it() {
    let config = LoggingConfig {
        level: LogLevel::Error,
        ..config()
    };

    let record = record_of(&config, || {
        run(async {
            let request = context!(correlation_id = ID).entered();
            let resize = async { error!("media.resize.failed", "m") };
            let resize = tokio::spawn(resize.instrument(info_span!("resize", image.id = 5)));
            drop(request);
            resize.await.expect("the task ends");
        });
    });

    assert_eq!(record["correlation_id"], ID);
    assert_eq!(record.get("image.id"), None);
}

#[test]
fn an_incoming_correlation_id_is_kept_if_it_is_a_uuid() {
    assert_eq!(correlation_id_of(Some(ID)), ID);
    assert_eq!(correlation_id_of(Some(&ID.to_uppercase())), ID);
}

#[test]
fn a_missing_or_invalid_correlation_id_is_replaced() {
    for incoming in [None, Some(""), Some("42"), Some("<script>")] {
        let id = Uuid::parse_str(&correlation_id_of(incoming)).expect("the new id is a UUID");

        assert_eq!(id.get_version_num(), 7, "{incoming:?}");
    }
}

#[test]
fn new_correlation_ids_sort_by_their_creation() {
    let first = correlation_id_of(None);
    let second = correlation_id_of(None);

    assert!(first < second, "{first} is not before {second}");
}

#[test]
fn the_innermost_context_with_a_correlation_id_names_the_current_one() {
    output_of(&config(), || {
        assert_eq!(current_correlation_id(), None);

        let _batch = context!(correlation_id = "outer").entered();
        let _request = context!(correlation_id = ID).entered();
        let _image = context!(image.id = 5).entered();
        assert_eq!(current_correlation_id().as_deref(), Some(ID));
    });
}
