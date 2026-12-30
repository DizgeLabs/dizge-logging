use std::error::Error;

use axum::Router;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::routing::get;
use dizge_logging::{
    Environment, LogLevel, LoggingConfig, configure_with, log_request, outgoing_headers,
};
use opentelemetry::global::set_text_map_propagator;
use opentelemetry::trace::TracerProvider;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use reqwest::Client;
use tokio::net::TcpListener;

async fn read_image() -> Result<String, StatusCode> {
    let file = Client::new()
        .get("http://127.0.0.1:3001/files/5")
        .headers(outgoing_headers())
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    file.text().await.map_err(|_| StatusCode::BAD_GATEWAY)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let provider = SdkTracerProvider::builder().build();
    let spans = tracing_opentelemetry::layer().with_tracer(provider.tracer("media-service"));
    set_text_map_propagator(TraceContextPropagator::new());
    configure_with(
        &LoggingConfig {
            service_name: "media-service".into(),
            service_version: "1.2.0".into(),
            environment: Environment::Development,
            level: LogLevel::from_env()?,
        },
        spans,
    )?;

    let storage = Router::new()
        .route("/files/{id}", get(async || "pixels"))
        .layer(from_fn(log_request));
    let storage = axum::serve(TcpListener::bind("127.0.0.1:3001").await?, storage);
    tokio::spawn(storage.into_future());

    let images = Router::new()
        .route("/images/{id}", get(read_image))
        .layer(from_fn(log_request));
    axum::serve(TcpListener::bind("127.0.0.1:3000").await?, images).await?;
    Ok(())
}
