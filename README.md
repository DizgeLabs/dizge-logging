# dizge-logging

Logs for Rust services, written as JSON. Each log entry is one line, called a *record*, and a log
system can search its fields without guessing. The library is built on
[`tracing`](https://docs.rs/tracing), which most Rust libraries use, so their logs get the same form.

- **Known secrets are masked.** A password or a token that ends up in a record by accident is replaced
  with `[redacted]`, if its name or its shape is a known one. It does not find every secret.
- **You can follow one request.** All records of a request carry the same number, also those of the other
  services it went through.
- **Searches keep working.** Each kind of record has an *event name*, such as `media.image.resized`, that
  stays the same when somebody rewords the message. A name in the wrong form does not compile.
- **Crashes are logged too.** When the code panics, you get a record that says where.
- **You can see more without a restart.** The level can be changed while the service runs.

## Install

```bash
cargo add dizge-logging
```

You need Rust 1.99 or later. The library is tested on Linux. It is at an early version, so its
functions can still change. The
[changelog](https://github.com/DizgeLabs/dizge-logging/blob/main/CHANGELOG.md) says what changed in each
version.

## Use

Call `configure` once, at the start of `main`. After that, log from anywhere:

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

`info!` takes the event name, then as many fields as you like, then a message. This is the record, on a
single line in reality:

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

`LogLevel::from_env` reads the level from the environment variable `LOG_LEVEL`. Without it, the level
is `INFO`.

While you develop, set `Environment::Development`. A terminal then shows the same record in a form that is
easier to read:

```text
12:11:55.771Z  INFO Image resized [media.image.resized] duration_ms=842 image.id="104233"
```

## What else it can do

| You want to | Read |
|---|---|
| Log an error, with the errors that caused it | [Log an error](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/log-an-error.md) |
| Find all records of one request | [Follow a request](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/follow-a-request.md) |
| Get one record for each request of an axum service | [Log HTTP requests](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/log-http-requests.md) |
| See more or fewer records | [Change the level](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/change-the-level.md) |
| Know which secrets are found | [What is masked](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/what-is-masked.md) |
| See how long each step of a request took | [Send spans to OpenTelemetry](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/send-spans-to-opentelemetry.md) |
| Run several services in one program | [Several services in one program](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/several-services-in-one-program.md) |
| Know what each field means | [Fields of a record](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/fields-of-a-record.md) |

The folder [`examples`](https://github.com/DizgeLabs/dizge-logging/tree/main/examples) has a small
program for most of them.

## Good to know

- Masking recognizes a secret by the name next to it or by its shape, so it cannot find every one. Do
  not log a value that must never leave the service.
- A record has at most 64 KB. If one is longer, its longest texts are cut in the middle, and their
  beginning and end remain.
- `configure` works once in a process. If something else has already set up logging there, it returns
  an error.

## Development

You need [Task](https://taskfile.dev). The tasks themselves come from
[dizge-repo-kit](https://github.com/DizgeLabs/dizge-repo-kit).

```bash
task tools   # once, installs what the tasks use
task check   # before a push
task test    # every test
```

[How it works](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/development/how-it-works.md) explains the code.

## License

[MIT](https://github.com/DizgeLabs/dizge-logging/blob/main/LICENSE)
