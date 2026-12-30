//! The ids of a request on their way through two real services.

use std::process::Command;

use serde_json::{Deserializer, Value};

#[test]
fn the_records_of_both_services_carry_the_ids_of_the_caller() {
    let output = Command::new(env!("CARGO"))
        .args(["run", "--quiet", "--features", "axum"])
        .args(["--example", "calling_service"])
        .output()
        .expect("cargo runs the example");
    // A panic of the service is a record too: only the exit code tells it apart.
    assert!(output.status.success(), "{output:?}");

    let records: Vec<Value> = Deserializer::from_slice(&output.stdout)
        .into_iter()
        .map(|record| record.expect("stdout holds only records"))
        .collect();
    let [file, image, _] = records.as_slice() else {
        panic!("each request is one record: {records:?}");
    };

    assert_eq!(file["http.route"], "/files/{id}");
    assert_eq!(image["http.route"], "/images/{id}");
    for record in [file, image] {
        assert_eq!(record["trace_id"], "0af7651916cd43dd8448eb211c80319c");
        assert_eq!(
            record["correlation_id"],
            "01a2c406-60b2-72cb-86dd-a1b8642a7d35"
        );
    }
    assert_ne!(file["span_id"], image["span_id"]);
}
