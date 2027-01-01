//! The spans of a real process.

use std::process::Command;

use serde_json::{Deserializer, Value};

#[test]
fn a_record_names_the_span_that_opentelemetry_exports() {
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--example", "traced_service"])
        .output()
        .expect("cargo runs the example");
    // A panic of the service is a record too: only the exit code tells it apart.
    assert!(output.status.success(), "{output:?}");

    let records: Vec<Value> = Deserializer::from_slice(&output.stdout)
        .into_iter()
        .map(|record| record.expect("stdout holds only records"))
        .collect();
    let [failed, exported] = records.as_slice() else {
        panic!("the service writes two records: {records:?}");
    };

    assert!(failed["trace_id"].is_string());
    assert_eq!(failed["trace_id"], exported["resize.trace_id"]);
    assert_eq!(failed["span_id"], exported["resize.span_id"]);
    assert_eq!(failed["image.id"], 5);
    assert_eq!(failed["service.name"], "images");
    assert_eq!(exported["trace_id"], Value::Null);
}
