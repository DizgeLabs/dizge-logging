# What is masked

Passwords and other secrets easily end up in a log by accident, and many people can read a log. Before a
record is written, this library looks for secrets in it and puts `[redacted]` in their place.

This is a safety net and not a guarantee. It recognizes secrets by the name next to them or by their
shape. A secret that has neither is written as it is; [see below](#what-is-not-masked).

It covers every value in a record: your own fields, the text of errors and panics, and what other
libraries log.

## Fields with the name of a secret

The value of a field is masked if its name ends with one of these words. Upper and lower case make no
difference:

`api key`, `access key`, `private key`, `session id`, `password hash`, `authorization`, `cookie`, `otp`,
`passphrase`, `passwd`, `password`, `pin`, `pwd`, `secret`, `token`

The names of two words can be written as `api_key`, `api-key`, `api.key` or `apiKey`.

| Field | Masked? |
|---|---|
| `password`, `db_password`, `storage.password` | Yes |
| `accessToken`, `refresh_token` | Yes |
| `token_count`, `password_changed` | No, the name only begins with the word |

```rust
use dizge_logging::info;

info!("media.storage.opened", storage.password = "hunter2", "Storage opened");
```

```json
{"message": "Storage opened", "storage.password": "[redacted]"}
```

## Secrets inside a text

A text is searched too, and only the secret is replaced. The rest stays readable:

| In the text | Written |
|---|---|
| `postgres://app:hunter2@db:5432/images` | `postgres://[redacted]db:5432/images` |
| `GET /images?token=abc&size=5` | `GET /images?token=[redacted]&size=5` |
| `Authorization: Basic dXNlcjpwYXNz` | `Authorization: [redacted]` |
| `Cookie: a=1; b=2` | `Cookie: [redacted]` |
| `sent Bearer 2YotnFZFEjr1zCsicMWpAA== twice` | `sent Bearer [redacted] twice` |
| `jwt eyJhbGciOi.eyJzdWIi.SflK-x expired` | `jwt [redacted] expired` |

The names from the list above work inside a text as well, if a `=` or a `:` follows: `password=...` or
`"api_key": "..."`.

## What is not masked

- **A secret without a name that tells.** In `value = "hunter2"`, or in the text `my password is hunter2`,
  nothing marks `hunter2` as a secret.
- **The fields of a span.** If you [send spans to OpenTelemetry](send-spans-to-opentelemetry.md), they go
  there directly and are not searched.
- **Anything that is not a record,** such as the output of `println!`.

So the first rule stays the same: do not log a value that must never leave the process. If a secret does
have to be a field, give the field one of the names above.
