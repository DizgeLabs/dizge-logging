# Several services in one program

Usually one program is one service, and every record has the `service_name` of `LoggingConfig`. Some
programs run several services at once, for example a desktop application that brings everything it needs.
Their records would then all have the same name. This page shows how each service gets its own.

## Name each service where you start it

Call `service` with the name, and connect it to the work of that service with `instrument`:

```rust
use dizge_logging::{Instrument, info, service};

async fn run_storage() {
    info!("media.storage.opened", "Storage opened");
}

async fn run_resizer() {
    info!("media.resizer.started", "Resizer waits for images");
}

async fn run_everything() {
    info!("media.desktop.started", "Program started");
    tokio::join!(
        run_storage().instrument(service("image-storage")),
        run_resizer().instrument(service("image-resizer")),
    );
}
```

Every record written inside has that name in `service.name`. The services themselves do not know about
it, so the same code can also run as a program of its own. With `media-desktop` as the `service_name` of
the program, the records are:

```json
{"message": "Program started", "service.name": "media-desktop"}
{"message": "Storage opened", "service.name": "image-storage"}
{"message": "Resizer waits for images", "service.name": "image-resizer"}
```

- A record outside of every service has the name of the program.
- If one service runs inside another, the inner name is used.
- Panics, and libraries that use the crate `log`, get the name too.
- `service.version` and `deployment.environment.name` are always those of the program.

In a terminal during development, a line shows the name only if it is not the one of the program:

```text
21:57:59.616Z  INFO Program started [media.desktop.started]
21:57:59.616Z  INFO Storage opened [media.storage.opened] service.name="image-storage"
```

In code that is not async, use `entered`, as with
[`context!`](follow-a-request.md#put-the-same-fields-on-many-records):

```rust
use dizge_logging::{info, service};

fn empty_cache() {
    let _storage = service("image-storage").entered();
    info!("media.cache.emptied", "Cache emptied");
}
```

## Tasks that a service starts

A task started with `tokio::spawn` does not know the service it was started in, so its records have the
name of the program. Hand the name over with `in_current_span`:

```rust
use dizge_logging::{Instrument, info};

async fn write_thumbnail() {
    info!("media.thumbnail.written", "Thumbnail written");
}

async fn run_resizer() {
    tokio::spawn(write_thumbnail().in_current_span());
}
```

`axum::serve` starts such a task for each connection, and you cannot change that call. Name the service
once more, in the last layer of its routes:

```rust
use axum::Router;
use axum::extract::Request;
use axum::middleware::{Next, from_fn};
use axum::routing::get;
use dizge_logging::{Instrument, log_request, service};

fn routes() -> Router {
    Router::new()
        .route("/images/{id}", get(async || "an image"))
        .layer(from_fn(log_request))
        .layer(from_fn(async |request: Request, next: Next| {
            let answer = next.run(request);
            answer.instrument(service("image-storage")).await
        }))
}
```
