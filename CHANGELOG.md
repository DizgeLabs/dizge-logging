# Changelog

What changed in each version, for people who use the library. The newest version is at the top.

The groups are those of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). A change that can break
your code begins with **Breaking**. Until version 0.1.0, every new version may contain one, so Cargo
does not move you to the next version by itself.

## [0.0.3] - 2027-01-02

### Added

- `service("image-storage")` gives a part of a program its own `service.name`, for programs that
  [run several services](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/several-services-in-one-program.md)
  at once. In a terminal, a line shows the name if it is not the one of the program.

## [0.0.2] - 2026-12-31

### Added

- `Infallible` from the standard library works wherever a `ClassifiedError` is asked for. Work that cannot
  fail no longer needs an error type that you make up.

## [0.0.1] - 2026-12-30

The first version.

### Added

- Logs as JSON, one line for each record, with `error!`, `warn!`, `info!`, `debug!` and `trace!`. A wrong
  event name, or a value inside the message, does not compile.
- A form that is easier to read, in a terminal during development.
- Passwords, tokens and other secrets are replaced with `[redacted]`.
  [What is masked](https://github.com/DizgeLabs/dizge-logging/blob/main/docs/what-is-masked.md) also says
  which ones are not found.
- An error is logged with its class and the errors that caused it. A panic is logged too, with its place in
  the code.
- One number on all records of a request, also across services: `context!`, `correlation_id_of`, and
  `outgoing_headers` with the feature `http`.
- One record for each request of an axum service: `log_request`, with the feature `axum`.
- A level that can be changed while the service runs, for the whole service or for one library.
- The number of the OpenTelemetry trace and span on each record, with `configure_with`. It needs version
  0.33 of `opentelemetry`.
- Records of libraries that use the crate `log` have the same form.

[0.0.3]: https://github.com/DizgeLabs/dizge-logging/releases/tag/v0.0.3
[0.0.2]: https://github.com/DizgeLabs/dizge-logging/releases/tag/v0.0.2
[0.0.1]: https://github.com/DizgeLabs/dizge-logging/releases/tag/v0.0.1
