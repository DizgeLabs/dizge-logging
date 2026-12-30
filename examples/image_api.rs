use std::error::Error;
use std::net::SocketAddr;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::middleware::from_fn;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use dizge_logging::{
    ClassifiedError, Environment, LogLevel, LoggingConfig, configure, failure_response, info,
    log_request,
};
use serde_json::json;
use tokio::net::TcpListener;

#[derive(Debug, thiserror::Error)]
#[error("image {0} is not in the storage")]
struct ImageNotFound(u32);

impl ClassifiedError for ImageNotFound {
    fn error_type(&self) -> &'static str {
        "image_not_found"
    }
}

impl IntoResponse for ImageNotFound {
    fn into_response(self) -> Response {
        let status = StatusCode::NOT_FOUND;
        let problem = json!({
            "type": format!("/problems/{}", self.error_type()),
            "title": "Image not found",
            "status": status.as_u16(),
        });
        let content_type = [("content-type", "application/problem+json")];
        failure_response(&self, (status, content_type, Json(problem)))
    }
}

async fn read_image(Path(id): Path<u32>) -> Result<String, ImageNotFound> {
    if id > 100 {
        return Err(ImageNotFound(id));
    }
    info!("media.image.read", image.id = id, "Image read");
    Ok(format!("image {id}"))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::from_env()?,
    })?;

    let service = Router::new()
        .route("/images/{id}", get(read_image))
        .layer(from_fn(log_request))
        .into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(TcpListener::bind("127.0.0.1:3000").await?, service).await?;
    Ok(())
}
