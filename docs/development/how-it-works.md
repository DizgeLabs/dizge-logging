# How it works

This page is for people who change the library. It follows one record from the call to the output, and
then explains the decisions that the code alone does not show.

The library is built on `tracing`, which most Rust programs use to write log entries. `tracing` passes
each entry to a *layer*, a piece of code that decides what to do with it. This library is such a layer,
with macros in front of it.

## The way of a record

| Step | File |
|---|---|
| 1. `info!` checks the event name and the message while the caller's code compiles, and hands the entry to `tracing`. | `macros.rs`, `event.rs` |
| 2. `LevelSwitch` decides whether the level is high enough. | `switch.rs` |
| 3. `JsonLayer` collects the fields of every `context!` around the call, and the name of the innermost `service`. | `layer.rs`, `context.rs` |
| 4. The fields of the entry and those of the library are added. Each value is searched for secrets on its way in. | `record.rs`, `redaction.rs`, `exception.rs`, `trace.rs` |
| 5. The record becomes a line of JSON, and is cut if it is too long. In a terminal it becomes readable text. | `line.rs`, `console.rs` |
| 6. The layer writes the whole line at once. | `layer.rs` |

These files bring in entries from other places:

| File | Where the entries come from |
|---|---|
| `log_crate.rs` | Libraries that use the older crate `log` instead of `tracing` |
| `panic_hook.rs` | Panics |
| `request.rs`, `propagation.rs` | HTTP requests, and the ids that travel in their headers |

`config.rs` puts all of this together in `configure`.

## Decisions

**Every value passes through `Fields::insert`.** Masking happens there and nowhere else. If you add a new
way for a value to enter a record, use that function. Otherwise the value is not masked.

**A context is a span.** `tracing` already knows which spans are open around a piece of code, also when
async work pauses and continues. `context!` uses that and opens a span with a special name. The spans of
other libraries are not copied into records, because they can hold anything, such as a whole address with
a password in it. The special spans are in turn not sent to OpenTelemetry.

**`service` opens the same kind of span, under another name.** That is how a name given by `service` is
told apart from a `service.name` that somebody wrote in a `context!`, which is not used.

**The level answers "sometimes", never "always".** `tracing` asks once for each call in the code whether
it is interesting, and remembers an "always". There is a catch: `enabled!` asks the same question
without writing anything, and its answer was then used for the next span too, which got lost. With
"sometimes", `tracing` asks again every time. The test for it is in `tests/unit/switch.rs`.

**The bridge to `log` is our own.** The ready-made one of `tracing-log` answers that every level is
enabled, so libraries do work for records that are never written.

**Three libraries are never heard.** Masking uses the crate `regex`. If `regex` logged something while a
record is being masked, that new record would wait for the first one, and the first one for the new one,
forever. `UNHEARD` in `log_crate.rs` names the crates this concerns.

**`configure` first looks whether something is installed already.** A logger for the crate `log` cannot be
removed once it is there. So the check comes before anything is changed, and a call that fails leaves
nothing behind.

**The record of a request is written when `Summary` is dropped.** Rust drops a value when its code ends,
also if it ends with a panic or because the client left. A record written at the end of the function would
be missing in exactly those cases.

**`exception.stacktrace` holds the causes of an error.** Rust does not remember which functions an error
came through, but an error can name the one that caused it.

## Tests

| Folder | What is tested |
|---|---|
| `tests/unit/` | The library inside the test. Helpers are in `common.rs`. |
| `tests/integration/` | Small programs that run as a process of their own, because `configure` can be called only once in a process. The programs are in the same folder and listed in `Cargo.toml` as examples. |
| `tests/integration/refused/` | Calls that must not compile, each with the message the compiler gives |
| `README.md` and `docs/` | Every Rust example in them is compiled, and run unless it is marked `no_run` |

After a change to a message of the compiler, write the expected ones again and read the difference:

```bash
TRYBUILD=overwrite cargo test --all-features --test integration refused
```
