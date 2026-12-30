# Follow a request

A service works on many requests at the same time, so their records are mixed together in the log.
This page shows how to put the same number on every record of one request. You can then search for
that number and see the whole story of the request, also when it went through several services.

The number is called the *correlation id*. In a record, it is the field `correlation_id`.

If your service uses axum, [`log_request`](log-http-requests.md) already does what this page
describes for each HTTP request. Read on for work that does not start with an HTTP request, or to
add fields of your own.

## Put the same fields on many records

`context!` takes fields. Every record written inside the context gets them, also the ones written
by functions that know nothing about it:

```rust
use dizge_logging::{Instrument, context, correlation_id_of, info};

async fn resize(image_id: &str) {
    info!("media.resize.started", image.id = image_id, "Resize started");
    // ...
    info!("media.image.resized", image.id = image_id, "Image resized");
}

async fn handle_two_requests() {
    let first = context!(correlation_id = correlation_id_of(None));
    let second = context!(correlation_id = correlation_id_of(None));
    tokio::join!(
        resize("104233").instrument(first),
        resize("104234").instrument(second),
    );
}
```

The two requests run at the same time and their records are mixed, but each record says which
request it belongs to:

```json
{"message": "Resize started", "image.id": "104233", "correlation_id": "01a2c6dc-17ca-7288-9ffb-825f54d13d34"}
{"message": "Resize started", "image.id": "104234", "correlation_id": "01a2c6dc-17ec-71a6-9932-e4971ee992a7"}
{"message": "Image resized", "image.id": "104234", "correlation_id": "01a2c6dc-17ec-71a6-9932-e4971ee992a7"}
{"message": "Image resized", "image.id": "104233", "correlation_id": "01a2c6dc-17ca-7288-9ffb-825f54d13d34"}
```

`.instrument(context)` connects the context to one piece of async work. In code that is not async,
use `entered`. The context then lasts until the variable goes out of scope:

```rust
use dizge_logging::{context, info};

fn resize_all(image_ids: &[&str]) {
    for id in image_ids {
        let _image = context!(image.id = *id).entered();
        info!("media.image.resized", "Image resized");
    }
}
```

Give the variable a name, as in `_image`. With `let _ = ...`, Rust throws the value away at once and
the context ends before the first record.

A context can be opened inside another one. A record then has the fields of both. If both have a
field with the same name, the inner one is used, and a field written in the record itself is
used before either.

## Tasks that you start

A task started with `tokio::spawn` does not know the context it was started in, so its records have no
correlation id. Hand the context over with `in_current_span`:

```rust
use dizge_logging::{Instrument, info};

async fn write_thumbnail() {
    info!("media.thumbnail.written", "Thumbnail written");
}

async fn handle() {
    tokio::spawn(write_thumbnail().in_current_span());
}
```

## Where the number comes from

`correlation_id_of` decides which number to use. Give it the number that came with the request, if
there was one:

- If it is a UUID, it is kept. The service that called you uses the same one, so the records of both
  services belong together. A UUID is a 36-character id like the ones above.
- If there was none, or it is something else, you get a new UUID. Anybody can send a request with any
  text in this place, and that text should not end up in your logs.

## Pass the number on to the next service

When your service calls another one, send the number along. `outgoing_headers` returns the HTTP headers
to add to the call. It needs the feature `http`:

```bash
cargo add dizge-logging --features http
```

```rust
use dizge_logging::outgoing_headers;

async fn read_file(client: &reqwest::Client) -> Result<String, reqwest::Error> {
    let answer = client
        .get("http://storage/files/5")
        .headers(outgoing_headers())
        .send()
        .await?;
    answer.text().await
}
```

Call it inside the context, because that is where it finds the number. The number travels in the
header `x-correlation-id`. If the other service uses `log_request`, it picks the number up by itself.
Otherwise it reads the header and passes the value to `correlation_id_of`.

A service that sends spans to OpenTelemetry passes on a second number in the same way.
[Send spans to OpenTelemetry](send-spans-to-opentelemetry.md) explains it.
