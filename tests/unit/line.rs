//! A record is one line of at most 65,536 bytes.

use dizge_logging::debug;
use serde_json::Value;

use crate::common::{config, output_of};

const MAX_BYTES: usize = 65_536;

const CUT: &str = "...[truncated]...";

/// Fails when the line is too long.
fn cut_record_of(log: impl FnOnce()) -> Value {
    let line = output_of(&config(), log);
    assert!(line.len() <= MAX_BYTES, "{} bytes", line.len());

    let record: Value = serde_json::from_str(&line).expect("the output is one record");
    assert_eq!(record["logging.truncated"], true);
    record
}

fn length_of(record: &Value, name: &str) -> usize {
    record[name].as_str().expect("the field is a text").len()
}

#[test]
fn a_record_loses_nothing_up_to_the_limit() {
    let line_with = |detail: &str| output_of(&config(), || debug!(detail = detail, "m"));
    let room = MAX_BYTES - line_with("x").len() + 1;

    let full = line_with(&"x".repeat(room));
    assert_eq!(full.len(), MAX_BYTES);
    assert!(!full.contains("truncated"));

    let cut = line_with(&"x".repeat(room + 1));
    assert!(cut.len() <= MAX_BYTES);
    assert!(cut.contains(CUT));
}

#[test]
fn a_cut_text_keeps_both_ends() {
    // "ş" is two bytes: with one of the edges the cut falls inside a letter.
    for edge in ["|", "||"] {
        let text = format!("{edge}{}{edge}", "ş".repeat(50_000));

        let record = cut_record_of(|| debug!(detail = text, "m"));

        let detail = record["detail"].as_str().expect("the detail is a text");
        let (head, tail) = detail.split_once(CUT).expect("the middle is cut");
        assert!(head.starts_with(edge) && tail.ends_with(edge));
        assert!(head.len() > 32_000 && tail.len() > 32_000);
    }
}

#[test]
fn texts_are_cut_in_a_fixed_order() {
    let long = "x".repeat(40_000);

    let record = cut_record_of(|| {
        tracing::debug!(
            a_short = "x".repeat(5_000),
            b_long = long,
            exception.message = long,
            exception.stacktrace = long,
            "{long}"
        );
    });

    assert_eq!(length_of(&record, "exception.stacktrace"), 1024 + CUT.len());
    assert_eq!(length_of(&record, "b_long"), 1024 + CUT.len());
    assert_eq!(length_of(&record, "a_short"), 1024 + CUT.len());
    assert!((10_000..40_000).contains(&length_of(&record, "exception.message")));
    assert_eq!(length_of(&record, "message"), 40_000);
}

#[test]
fn a_stack_trace_is_cut_before_a_longer_field() {
    let record = cut_record_of(|| {
        debug!(
            exception.stacktrace = "x".repeat(30_000),
            detail = "x".repeat(50_000),
            "m"
        );
    });

    assert!(length_of(&record, "exception.stacktrace") < 30_000);
    assert_eq!(length_of(&record, "detail"), 50_000);
}

#[test]
fn the_longest_field_of_a_caller_is_cut_first() {
    let record = cut_record_of(|| {
        debug!(
            a_short = "x".repeat(5_000),
            b_long = "x".repeat(70_000),
            "m"
        );
    });

    assert_eq!(length_of(&record, "a_short"), 5_000);
    assert!(length_of(&record, "b_long") > 50_000);
}

#[test]
fn a_record_of_many_long_texts_still_fits() {
    // One byte here, six in JSON: "\u0001".
    let long = "\u{1}".repeat(8_000);

    let record = cut_record_of(|| {
        debug!(
            a = long,
            b = long,
            c = long,
            d = long,
            e = long,
            f = long,
            g = long,
            h = long,
            i = long,
            j = long,
            k = long,
            l = long,
            size = 5,
            "m"
        );
    });

    assert_eq!(record["size"], 5);
    assert_eq!(record["message"], "m");
    assert_eq!(record["service.name"], "media-service");
}
