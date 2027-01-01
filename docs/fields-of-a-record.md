# Fields of a record

A record is one line of JSON on the standard output. This page lists every field the library writes, and
then the rules for the fields you add.

Most names come from [OpenTelemetry](https://opentelemetry.io/docs/specs/semconv/), a standard that many
log tools know. That is why some of them are longer than you would expect.

## In every record

| Field | What it says | Example |
|---|---|---|
| `timestamp` | When it was written, in UTC, to the millisecond | `2026-12-30T12:10:42.468Z` |
| `severity_text` | The level | `INFO` |
| `severity_number` | The level as a number, so that you can search for "`WARN` or above" | `9` |
| `message` | What happened, for a person | `Image resized` |
| `otel.scope.name` | The module of the code that wrote it | `media_service::resize` |
| `service.name` | From `LoggingConfig`, unless the program runs [several services](several-services-in-one-program.md) | `media-service` |
| `service.version` | From `LoggingConfig` | `1.2.0` |
| `deployment.environment.name` | From `LoggingConfig`: `development`, `test`, `staging` or `production` | `production` |
| `logging.type` | `app`, unless the record says otherwise | `app` |

The numbers of the levels are 1 for `TRACE`, 5 for `DEBUG`, 9 for `INFO`, 13 for `WARN` and 17 for
`ERROR`.

`logging.type` is for systems that keep some records apart, for example those about who changed what.
Write `logging.type = "audit"` in such a record, and the system that collects your logs can send it to
another place.

## When there is something to say

| Field | When |
|---|---|
| `otel.event.name` | The record has an event name; see below |
| `correlation_id` | The record belongs to a request: [Follow a request](follow-a-request.md) |
| `trace_id`, `span_id` | The service uses OpenTelemetry: [Send spans to OpenTelemetry](send-spans-to-opentelemetry.md) |
| `error.type`, `exception.message`, `exception.type`, `exception.stacktrace` | An error or a panic: [Log an error](log-an-error.md) |
| `code.file.path`, `code.line.number` | A panic |
| `http.request.method`, `http.route`, `url.path`, `http.response.status_code`, `client.address`, `duration_ms` | The end of an HTTP request: [Log HTTP requests](log-http-requests.md) |
| `logging.truncated` | The record was too long and has been cut; see below |

## Event names

A message is written for people, and somebody will improve its wording one day. A search or an alert that
looks for the old wording then finds nothing. The event name is there for those: it stays the same.

It has three parts, `<domain>.<object>.<action>`, such as `media.image.resized`. Each part starts with a
lowercase letter and continues with lowercase letters, digits or `_`.

`error!`, `warn!` and `info!` need an event name. For `debug!` and `trace!` you can leave it out, because
nobody builds an alert on them. A name in the wrong form does not compile:

```text
error[E0080]: evaluation panicked: an event name is <domain>.<object>.<action>, in lowercase: media.image.resized
```

## Your own fields

```rust
use dizge_logging::info;

info!(
    "media.image.resized",
    image.id = "104233",
    duration_ms = 842,
    "Image resized"
);
```

- The fields stand between the event name and the message. A dot in a name groups fields that belong
  together: `image.id`, `image.width`.
- A number stays a number and `true` stays `true`, so that a log tool can compare them.
- Put values in fields and not in the message. `"Image {id} resized"` does not compile. With a fixed
  message, you can count how often something happened.
- A field that is `None` or an empty text is left out.
- A value is a text, a number, `true` or `false`, or an error. Turn anything else into a text first:
  `image.size = size.to_string()`.
- The fields that say when, where and by whom a record was written belong to the library. If you write
  one of them yourself, such as `timestamp` or `service.name`, your value is not used.

## Long records

Many systems that collect logs refuse a very long line or break it into pieces. A record therefore has at
most 64 KB.

If one is longer, its texts are cut in the middle, so that the beginning and the end remain, with
`...[truncated]...` between them. The list of causes of an error is cut first and the message last, and
the record gets the field `logging.truncated` with the value `true`.

## If the output cannot be written

If the standard output refuses a record, for example because the disk is full, the record goes to the
standard error output instead, together with the reason.

## In a terminal

JSON is hard to read for a person. With `Environment::Development`, and only if the output is a terminal, a
record looks like this:

```text
12:11:55.771Z  INFO Image resized [media.image.resized] duration_ms=842 image.id="104233"
```

If the output goes to a file or to another program, it is JSON, also in development. Set the environment
variable `NO_COLOR` to turn off the colors.
