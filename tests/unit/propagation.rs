//! The headers of a request to another service.

use dizge_logging::{context, outgoing_headers};

use crate::common::{config, output_of};

const ID: &str = "01a2c406-60b2-72cb-86dd-a1b8642a7d35";

#[test]
fn the_correlation_id_goes_with_a_request() {
    output_of(&config(), || {
        let _request = context!(correlation_id = ID).entered();

        assert_eq!(outgoing_headers()["x-correlation-id"], ID);
    });
}

#[test]
fn outside_a_request_no_header_goes() {
    output_of(&config(), || assert!(outgoing_headers().is_empty()));
}
