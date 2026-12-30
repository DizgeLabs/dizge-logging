# Change the level

Each record has a level that says how important it is: `TRACE`, `DEBUG`, `INFO`, `WARN` or `ERROR`, from
the least to the most. The level of the process decides which ones are written. At `INFO`, the records
at `INFO`, `WARN` and `ERROR` are written, and `DEBUG` and `TRACE` are not.

## When the service starts

`LogLevel::from_env` reads the environment variable `LOG_LEVEL`:

```rust
use dizge_logging::{Environment, LogLevel, LoggingConfig, configure};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    configure(&LoggingConfig {
        service_name: "media-service".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Production,
        level: LogLevel::from_env()?,
    })?;
    Ok(())
}
```

```bash
LOG_LEVEL=DEBUG ./media-service
```

Without the variable, the level is `INFO`. A name that is not a level is an error, and the service in
this example does not start. If it started with `INFO` instead, a typing mistake such as `DEBG` would
leave you searching for records that are never written.

## While the service runs

A problem often shows itself only in a service that has been running for a while, and a restart would
make it go away. `configure` therefore returns a `LevelSwitch` that changes the level at once:

```rust
use dizge_logging::{LevelSwitch, LogLevel, debug, info};

fn resize(image_id: &str) {
    debug!(image.id = image_id, "Storage selected");
    info!("media.image.resized", image.id = image_id, "Image resized");
}

fn show_more(level: &LevelSwitch) {
    resize("104233");
    level.set(LogLevel::Debug);
    resize("104234");
}
```

The first call writes one record, the second one two:

```json
{"severity_text": "INFO", "message": "Image resized", "image.id": "104233"}
{"severity_text": "DEBUG", "message": "Storage selected", "image.id": "104234"}
{"severity_text": "INFO", "message": "Image resized", "image.id": "104234"}
```

The library does not decide who may change the level. You could connect the switch to an internal HTTP
address or to a signal. A `LevelSwitch` can be cloned, and every clone changes the same level.

## For one library

The records of the libraries your service uses are written too. If one of them writes too much or too
little, give it a level of its own:

```rust
use dizge_logging::{LevelSwitch, LogLevel};

fn quieter(level: &LevelSwitch) {
    level.set_library("sqlx", LogLevel::Warn);
}
```

Use the name the library has in your `Cargo.toml`. A library with its own level keeps it when you change
the level of the process.

Some libraries describe every connection they open at `DEBUG`, and those lines hide the records of your
service. They stay at `WARN` until you say otherwise: `h2`, `hyper`, `hyper-util`,
`opentelemetry`, `opentelemetry-http`, `opentelemetry-otlp`, `opentelemetry_sdk`, `reqwest`, `rustls`,
`tonic`, `tower` and `tower-http`. To see what `hyper` does, for example, call
`level.set_library("hyper", LogLevel::Debug)`.
