# dizge-logging

Structured JSON logging for Rust services, built on [`tracing`](https://docs.rs/tracing). Each
record is one line of JSON on stdout, with field names from
[OpenTelemetry](https://opentelemetry.io/docs/specs/semconv/).

- **Credentials are masked.** Passwords, tokens, cookies and the logins of URLs become `[redacted]`,
  also in the records of other libraries.
- **Event names are checked while your code compiles.** `media.image.resized` has the three parts it
  needs; `resized` is a compile error.
- **A record knows its request.** It carries the `correlation_id`, and the `trace_id` and `span_id`
  of OpenTelemetry.
- **Panics are records too,** and so is what other libraries write with the `log` crate.
- **The level can change while the process runs,** for the whole process or for one library.

## Install

```bash
cargo add dizge-logging
```

It needs Rust 1.99 or later and is tested on Linux. This is an early version: the API can still
change.

## Use

```rust
use dizge_logging::{Environment, LogLevel, LoggingConfig, configure, info};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Production,
        level: LogLevel::from_env()?,
    })?;

    info!("media.image.resized", image.id = "104233", duration_ms = 842, "Image resized");
    Ok(())
}
```

The record, on one line in reality:

```json
{
  "deployment.environment.name": "production",
  "duration_ms": 842,
  "image.id": "104233",
  "logging.type": "app",
  "message": "Image resized",
  "otel.event.name": "media.image.resized",
  "otel.scope.name": "media_service",
  "service.name": "media-service",
  "service.version": "1.2.0",
  "severity_number": 9,
  "severity_text": "INFO",
  "timestamp": "2026-12-30T11:48:51.146Z"
}
```

`LogLevel::from_env` reads `LOG_LEVEL`; without it the level is `INFO`. With
`Environment::Development`, a terminal shows readable lines instead of JSON.

| To | Use |
|---|---|
| Log an error with its class and its causes | `exception_of` |
| Give every record of a request the same fields | `context!` |
| Change the level of the running process | the `LevelSwitch` that `configure` returns |
| Send spans to OpenTelemetry | `configure_with` |
| Pass the ids on to another service | `outgoing_headers`, with the feature `http` |
| Write one record for each request of an axum service | `log_request`, with the feature `axum` |

[`examples`](examples) has a small program for each of these.

## Good to know

- Masking goes by the name of a field and by known patterns, so it cannot find every secret. Do not
  log a value that must never leave the process.
- A record has at most 64 KB. The longest texts of a larger one lose their middle.
- `logging.type` is `app`, unless a record says otherwise: with `logging.type = "audit"` a log
  collector can send it to another place.

## Development

The tasks come from [dizge-repo-kit](https://github.com/DizgeLabs/dizge-repo-kit) and need
[Task](https://taskfile.dev).

```bash
task tools   # once
task check   # before a push
task test    # every test
```

## License

[MIT](LICENSE)
