# Log an error

When something fails, you want to know two things: what kind of failure it was, and what caused it.
This page shows how to write a record that answers both.

## Name the kind of failure

A text such as "the storage did not answer" is good for a person. A program that counts failures or
raises an alert needs something else: a short name that stays the same when somebody improves the
text. This library calls that name the *class* of an error. An example is `storage_unreachable`.

Your error type gives its class by implementing `ClassifiedError`. Pass the error to `exception_of`
when you log it:

```rust
use std::io;

use dizge_logging::{ClassifiedError, error, exception_of};

#[derive(Debug, thiserror::Error)]
enum ResizeError {
    #[error("the storage did not answer")]
    StorageUnreachable(#[source] io::Error),
    #[error("the format is not supported")]
    UnsupportedFormat,
}

impl ClassifiedError for ResizeError {
    fn error_type(&self) -> &'static str {
        match self {
            Self::StorageUnreachable(_) => "storage_unreachable",
            Self::UnsupportedFormat => "unsupported_format",
        }
    }
}

fn log_failure(error: &ResizeError) {
    error!(
        "media.resize.failed",
        exception = exception_of(error),
        image.id = "104233",
        "Resize failed"
    );
}
```

The record:

```json
{
  "severity_text": "ERROR",
  "message": "Resize failed",
  "error.type": "storage_unreachable",
  "exception.message": "the storage did not answer",
  "exception.type": "failed_resize::ResizeError",
  "exception.stacktrace": "the storage did not answer\ncaused by: connection refused",
  "image.id": "104233"
}
```

| Field | What it says |
|---|---|
| `error.type` | The class |
| `exception.message` | The text of the error |
| `exception.type` | The name of the Rust type |
| `exception.stacktrace` | The error, then the error that caused it, then the cause of that one, each on its own line. The field is missing when the error has no cause. |

Keep the number of classes small, and never put a value such as an id into one. With
`image_104233_failed`, every image would become its own kind of failure and nothing could be counted.

## Log an error from another library

An error type you did not write has no class. Pass the error as it is:

```rust
use std::error::Error;
use std::io;

use dizge_logging::error;

let failure = io::Error::other("connection refused");
let failure: &dyn Error = &failure;
error!("media.resize.failed", exception = failure, "Resize failed");
```

Its `error.type` is then `_OTHER`, which means "not classified". If you know what the failure means at
that point in your code, write the class yourself, and it is used instead:

```rust
use std::error::Error;

use dizge_logging::error;

fn log_failure(failure: &(dyn Error + 'static)) {
    error!(
        "media.resize.failed",
        exception = failure,
        error.type = "storage_unreachable",
        "Resize failed"
    );
}
```

If you have a `Box<dyn Error>`, write `exception = &*failure`.

## Work that cannot fail

Some code asks you for an error type that has a class, even if your work never fails. You do not have to
make one up. Use `Infallible` from the standard library, the type for an error that cannot happen:

```rust
use std::convert::Infallible;

use dizge_logging::ClassifiedError;

trait Cleanup {
    type Error: ClassifiedError;

    fn run(&self) -> Result<(), Self::Error>;
}

struct ForgetThumbnails;

impl Cleanup for ForgetThumbnails {
    type Error = Infallible;

    fn run(&self) -> Result<(), Infallible> {
        Ok(())
    }
}
```

## Panics are logged for you

Rust *panics* when the code meets a mistake it cannot continue from, such as reading past the end of
a list. Normally it prints a few lines of plain text, which a log system cannot read. After
`configure`, a panic is a record like any other, and says where in the code it happened:

```json
{
  "severity_text": "ERROR",
  "message": "A thread panicked",
  "otel.event.name": "process.thread.panicked",
  "error.type": "panic",
  "exception.message": "index out of bounds: the len is 2 but the index is 2",
  "code.file.path": "examples/failing_service.rs",
  "code.line.number": 32
}
```

To also see which functions led to that line, start the service with the environment variable
`RUST_BACKTRACE=1`. The list is then in `exception.stacktrace`.
