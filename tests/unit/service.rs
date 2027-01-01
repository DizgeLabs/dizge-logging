//! Several services in one program.

use dizge_logging::{Instrument, LogLevel, LoggingConfig, context, debug, error, service};
use tokio::task::yield_now;

use crate::common::{config, output_of, record_of, records_of, run};

#[test]
fn services_that_take_turns_keep_their_own_name() {
    async fn run_service(name: &str) {
        debug!(expected = name, "started");
        yield_now().await;
        debug!(expected = name, "stopped");
    }

    let records = records_of(|| {
        run(async {
            tokio::join!(
                run_service("images").instrument(service("images")),
                run_service("videos").instrument(service("videos")),
            );
        });
    });

    let messages: Vec<_> = records.iter().map(|record| &record["message"]).collect();
    assert_eq!(messages, ["started", "started", "stopped", "stopped"]);
    for record in records {
        assert_eq!(record["service.name"], record["expected"]);
        assert_eq!(record["service.version"], "1.2.0");
    }
}

#[test]
fn the_innermost_service_names_a_record_until_it_ends() {
    let records = records_of(|| {
        let images = service("images").entered();
        let thumbnails = service("thumbnails").entered();
        debug!("inner");
        drop(thumbnails);
        debug!("outer");
        drop(images);
        debug!("outside");
    });

    assert_eq!(records[0]["service.name"], "thumbnails");
    assert_eq!(records[1]["service.name"], "images");
    assert_eq!(records[2]["service.name"], "media-service");
}

#[test]
fn a_service_without_a_name_has_the_one_around_it() {
    let record = record_of(&config(), || {
        let _images = service("images").entered();
        let _unnamed = service("").entered();
        debug!("m");
    });

    assert_eq!(record["service.name"], "images");
}

#[test]
fn a_service_name_written_by_hand_is_not_used() {
    let record = record_of(&config(), || {
        let _images = service("images").entered();
        let _request = context!(service.name = "by-hand").entered();
        debug!(service.name = "by-hand", "m");
    });

    assert_eq!(record["service.name"], "images");
}

#[test]
fn a_service_and_a_context_stand_in_any_order() {
    let records = records_of(|| {
        service("images").in_scope(|| {
            let _request = context!(image.id = 5).entered();
            debug!("m");
        });
        context!(image.id = 5).in_scope(|| {
            let _images = service("images").entered();
            debug!("m");
        });
    });

    for record in records {
        assert_eq!(record["service.name"], "images");
        assert_eq!(record["image.id"], 5);
    }
}

#[test]
fn no_level_turns_a_service_off() {
    let config = LoggingConfig {
        level: LogLevel::Error,
        ..config()
    };

    let record = record_of(&config, || {
        let _images = service("images").entered();
        error!("media.resize.failed", "m");
    });

    assert_eq!(record["service.name"], "images");
}

#[test]
fn a_cut_record_keeps_the_name_of_its_service() {
    let output = output_of(&config(), || {
        let _images = service("images").entered();
        debug!(detail = "x".repeat(70_000), "m");
    });

    assert!(output.contains(r#""logging.truncated":true"#));
    assert!(output.contains(r#""service.name":"images""#));
}
