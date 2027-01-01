//! The summary record of an HTTP request.

use std::net::SocketAddr;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::thread::sleep;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, Path, Request};
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use dizge_logging::{ClassifiedError, Instrument, debug, failure_response, log_request};
use serde_json::Value;
use tokio::task::yield_now;
use tower::ServiceExt;

use crate::common::{records_of, run};

const ID: &str = "01a2c406-60b2-72cb-86dd-a1b8642a7d35";

#[derive(Debug, thiserror::Error)]
enum ResizeError {
    #[error("the format is not supported")]
    UnsupportedFormat,
    #[error("the storage did not answer")]
    StorageUnreachable,
}

impl ClassifiedError for ResizeError {
    fn error_type(&self) -> &'static str {
        match self {
            Self::UnsupportedFormat => "unsupported_format",
            Self::StorageUnreachable => "storage_unreachable",
        }
    }
}

impl IntoResponse for ResizeError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::UnsupportedFormat => StatusCode::UNPROCESSABLE_ENTITY,
            Self::StorageUnreachable => StatusCode::SERVICE_UNAVAILABLE,
        };
        failure_response(&self, status)
    }
}

async fn read_image(Path(_): Path<u32>) {
    sleep(Duration::from_millis(5));
    debug!("Image read");
}

async fn broken() {
    panic!("no pixels");
}

fn service() -> Router {
    Router::new()
        .route("/images/{id}", get(read_image))
        .route("/bmp", get(async || ResizeError::UnsupportedFormat))
        .route("/stored", get(async || ResizeError::StorageUnreachable))
        .route("/slow", get(async || yield_now().await))
        .route("/broken", get(broken))
        .route("/healthz", get(async || "ok"))
        .route("/metrics", get(async || StatusCode::SERVICE_UNAVAILABLE))
        .layer(from_fn(log_request))
}

fn request(uri: &str) -> Request {
    let mut request = Request::new(Body::empty());
    *request.uri_mut() = uri.parse().expect("the address is valid");
    request
}

/// The records of one request to `service`.
fn records_of_a_request(request: Request) -> Vec<Value> {
    records_of(|| {
        run(async {
            let _ = service().oneshot(request).await;
        });
    })
}

fn summary_of(uri: &str) -> Value {
    let mut records = records_of_a_request(request(uri));
    assert_eq!(records.len(), 1, "{records:?}");
    records.remove(0)
}

#[test]
fn a_request_ends_with_one_summary_record() {
    let mut request = request("/images/5?token=hunter2");
    let headers = request.headers_mut();
    headers.insert("x-correlation-id", ID.parse().expect("the header is valid"));
    let client = ConnectInfo(SocketAddr::from(([10, 0, 0, 7], 4321)));
    request.extensions_mut().insert(client);

    let records = records_of_a_request(request);

    let [read, summary] = records.as_slice() else {
        panic!("the handler writes one record too: {records:?}");
    };
    assert_eq!(read["correlation_id"], ID);
    assert_eq!(read.get("url.path"), None);

    assert_eq!(summary["correlation_id"], ID);
    assert_eq!(summary["otel.event.name"], "http.request.completed");
    assert_eq!(summary["severity_text"], "INFO");
    assert_eq!(summary["http.request.method"], "GET");
    assert_eq!(summary["http.route"], "/images/{id}");
    assert_eq!(summary["url.path"], "/images/5");
    assert_eq!(summary["http.response.status_code"], 200);
    assert_eq!(summary["client.address"], "10.0.0.7");
    assert_eq!(summary.get("error.type"), None);
    let duration = summary["duration_ms"].as_f64();
    assert!(duration.is_some_and(|duration| (5.0..1_000.0).contains(&duration)));
}

#[test]
fn a_request_without_a_correlation_id_receives_one() {
    let mut forged = request("/bmp");
    let headers = forged.headers_mut();
    headers.insert(
        "x-correlation-id",
        "5".parse().expect("the header is valid"),
    );

    for request in [request("/bmp"), forged] {
        let records = records_of_a_request(request);

        let id = records[0]["correlation_id"].as_str();
        assert!(id.is_some_and(|id| id.len() == ID.len()));
    }
}

#[test]
fn a_failure_of_the_service_is_an_error_and_one_of_the_caller_is_not() {
    let summary = summary_of("/stored");
    assert_eq!(summary["severity_text"], "ERROR");
    assert_eq!(summary["message"], "HTTP request failed");
    assert_eq!(summary["http.response.status_code"], 503);
    assert_eq!(summary["error.type"], "storage_unreachable");
    assert_eq!(summary["exception.message"], "the storage did not answer");

    let summary = summary_of("/bmp");
    assert_eq!(summary["severity_text"], "INFO");
    assert_eq!(summary["message"], "HTTP request completed");
    assert_eq!(summary["http.response.status_code"], 422);
    assert_eq!(summary["error.type"], "unsupported_format");
}

#[test]
fn a_failure_without_an_error_is_named_by_its_status() {
    assert_eq!(summary_of("/images/five")["error.type"], "400");

    let summary = summary_of("/nowhere");
    assert_eq!(summary["error.type"], "404");
    assert_eq!(summary["severity_text"], "INFO");
    assert_eq!(summary.get("http.route"), None);
}

#[test]
fn the_path_hides_a_parameter_with_a_secret_name() {
    let ok = || get(async || ());
    let account = Router::new().route("/reset/{token}", ok());
    let service = Router::new()
        .route("/{id}/invite-{token}/{size}", ok())
        .route("/files/{*access_key}", ok())
        .route("/oauth/token", ok())
        .nest("/account", account.layer(from_fn(log_request)))
        .fallback(async || StatusCode::NOT_FOUND);
    let path_of = |uri: &str| {
        let service = service.clone().layer(from_fn(log_request));
        let records = records_of(|| {
            run(async {
                let _ = service.oneshot(request(uri)).await;
            });
        });
        let paths = records.iter().map(|record| record["url.path"].clone());
        paths.collect::<Vec<_>>()
    };

    assert_eq!(path_of("/5/invite-hunter2/xl"), ["/5/[redacted]/xl"]);
    assert_eq!(path_of("/files/a/b"), ["/files/[redacted]/[redacted]"]);
    assert_eq!(path_of("/oauth/token"), ["/oauth/token"]);
    // Both routers log this one, the inner first.
    assert_eq!(
        path_of("/account/reset/hunter2"),
        ["/account/reset/[redacted]"; 2]
    );
    assert_eq!(path_of("/no/route"), ["/no/route"]);
}

#[test]
fn only_a_failed_probe_is_a_record() {
    let records = records_of_a_request(request("/healthz"));
    assert!(records.is_empty(), "{records:?}");

    let summary = summary_of("/metrics");
    assert_eq!(summary["otel.event.name"], "http.probe.failed");
    assert_eq!(summary["severity_text"], "WARN");
}

#[test]
fn a_request_the_client_leaves_is_cancelled() {
    let records = records_of(|| {
        run(async {
            tokio::select! {
                biased;
                _ = service().oneshot(request("/slow")) => panic!("the handler waits"),
                () = async {} => {}
            }
        });
    });

    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["error.type"], "cancelled");
    assert_eq!(records[0]["severity_text"], "INFO");
    assert_eq!(records[0].get("http.response.status_code"), None);
    assert!(records[0]["correlation_id"].is_string());
}

#[test]
fn a_request_that_panics_is_a_failed_one() {
    let records = records_of(|| {
        let request = AssertUnwindSafe(|| {
            run(async {
                let _ = service().oneshot(request("/broken")).await;
            });
        });
        assert!(catch_unwind(request).is_err());
    });

    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["error.type"], "panic");
    assert_eq!(records[0]["severity_text"], "ERROR");
    assert!(records[0]["correlation_id"].is_string());
}

#[test]
fn a_request_carries_the_name_of_the_service_it_reaches() {
    let records = records_of(|| {
        run(async {
            let images = dizge_logging::service("images");
            let _ = service()
                .oneshot(request("/images/5"))
                .instrument(images)
                .await;
        });
    });

    assert_eq!(records.len(), 2);
    for record in records {
        assert_eq!(record["service.name"], "images");
        assert!(record["correlation_id"].is_string());
    }
}
