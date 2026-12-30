# Log HTTP requests

With one line, an axum service writes a record for each request it answers: which address was asked
for, how it ended and how long it took. This needs the feature `axum`:

```bash
cargo add dizge-logging --features axum
```

```rust,no_run
use std::net::SocketAddr;

use axum::Router;
use axum::extract::Path;
use axum::middleware::from_fn;
use axum::routing::get;
use dizge_logging::log_request;
use tokio::net::TcpListener;

async fn read_image(Path(id): Path<u32>) -> String {
    format!("image {id}")
}

async fn serve() -> std::io::Result<()> {
    let service = Router::new()
        .route("/images/{id}", get(read_image))
        .layer(from_fn(log_request))
        .into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(TcpListener::bind("127.0.0.1:3000").await?, service).await
}
```

Write `.layer(from_fn(log_request))` after the routes. axum applies a layer only to the routes that
were added before it.

A request for `/images/5` writes this:

```json
{
  "severity_text": "INFO",
  "message": "HTTP request completed",
  "otel.event.name": "http.request.completed",
  "http.request.method": "GET",
  "http.route": "/images/{id}",
  "url.path": "/images/5",
  "http.response.status_code": 200,
  "duration_ms": 0.129,
  "client.address": "127.0.0.1",
  "correlation_id": "01a2c6dc-56e7-73c9-a41d-6e1637c1054e"
}
```

- `http.route` is the route as you wrote it in the code, and `url.path` the address that was asked for.
  Use the first to count requests and the second to look at a single one.
- `duration_ms` is the time in milliseconds until the answer was ready to be sent.
- `client.address` is the address the connection came from. Behind a proxy, that is the proxy. The
  field is missing if you leave out `into_make_service_with_connect_info`.
- `correlation_id` is on every record written while the request is handled, not only on this one.
  [Follow a request](follow-a-request.md) explains what it is for.

## Which requests are errors

| How the request ended | Level | `error.type` |
|---|---|---|
| Status below 400 | `INFO` | none |
| Status 400 to 499 | `INFO` | the status, such as `404` |
| Status 500 or above | `ERROR` | the status, such as `503` |
| The code panicked | `ERROR` | `panic` |
| The client left before the answer | `INFO` | `cancelled`, and there is no status |

A status from 400 to 499 means that the caller asked for something wrong, and your service was right to
refuse it. It is not logged as an error, so that nobody is woken up for it.

## Say why a request failed

A status alone does not tell what went wrong. `failure_response` adds the error to the record. Use it
where you turn your error into an answer:

```rust
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use dizge_logging::{ClassifiedError, failure_response};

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
        failure_response(&self, (StatusCode::NOT_FOUND, "Image not found"))
    }
}
```

The second argument is the answer the caller gets, and it can be anything that axum accepts as an
answer. The error itself goes only to the log:

```json
{
  "message": "HTTP request completed",
  "http.response.status_code": 404,
  "url.path": "/images/500",
  "error.type": "image_not_found",
  "exception.message": "image 500 is not in the storage",
  "exception.type": "image_api::ImageNotFound"
}
```

[Log an error](log-an-error.md) explains `ClassifiedError`.

## Health checks

Many systems ask a service every few seconds whether it is still alive. Those requests would fill the
log, so a successful one to `/healthz` or `/metrics` writes nothing. If one panics or answers with a
status of 500 or above, you get a record at level `WARN` with the event name `http.probe.failed`.

## Secrets in an address

The part of an address after `?` is never written.

A secret can also be part of the path, as in a link that resets a password. It is masked if the name of
the parameter in your route looks like a secret:

| Route | Asked for | Written |
|---|---|---|
| `/reset/{token}` | `/reset/abc123` | `/reset/[redacted]` |
| `/invite/{code}` | `/invite/abc123` | `/invite/abc123` |

`code` can mean many things, so it is not masked. Call the parameter `invite_token`, and it is.
[What is masked](what-is-masked.md) lists the names. An address that matches no route is written as it
is, because there is no parameter name to go by.
