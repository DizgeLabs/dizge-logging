//! The macros a service logs with: an event name, fields, a message.

/// `error!("media.resize.failed", exception = exception_of(&error), "Resize failed")`
#[macro_export]
macro_rules! error {
    ($name:literal, $($rest:tt)*) => {
        $crate::__event!(ERROR, [$name], $($rest)*)
    };
}

/// `warn!("media.resize.delayed", image.id = id, "Resize delayed")`
#[macro_export]
macro_rules! warn {
    ($name:literal, $($rest:tt)*) => {
        $crate::__event!(WARN, [$name], $($rest)*)
    };
}

/// `info!("media.image.resized", image.id = id, "Image resized")`
#[macro_export]
macro_rules! info {
    ($name:literal, $($rest:tt)*) => { $crate::__event!(INFO, [$name], $($rest)*) };
}

/// `debug!(image.id = id, "Storage selected")`: the event name is optional.
#[macro_export]
macro_rules! debug {
    ($name:literal, $($rest:tt)*) => { $crate::__event!(DEBUG, [$name], $($rest)*) };
    ($($rest:tt)*) => { $crate::__event!(DEBUG, [], $($rest)*) };
}

/// `trace!(attempt = 2, "Storage asked")`: the event name is optional.
#[macro_export]
macro_rules! trace {
    ($name:literal, $($rest:tt)*) => { $crate::__event!(TRACE, [$name], $($rest)*) };
    ($($rest:tt)*) => { $crate::__event!(TRACE, [], $($rest)*) };
}

/// `context!(correlation_id = id)`: the records written inside it carry its fields.
#[macro_export]
macro_rules! context {
    ($($($key:ident).+ = $value:expr),+ $(,)?) => {
        $crate::_private::context_span($crate::_private::tracing::span!(
            target: $crate::_private::CONTEXT,
            // The highest level, so that no configured level turns it off.
            $crate::_private::tracing::Level::ERROR,
            "context",
            $($($key).+ = $value,)+
        ))
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __event {
    (
        $level:ident, [$($name:literal)?],
        $($($key:ident).+ = $value:expr,)* $message:literal $(,)?
    ) => {
        $crate::_private::tracing::event!(
            $(name: $crate::_private::event_name($name),)?
            $crate::_private::tracing::Level::$level,
            $($($key).+ = $value,)*
            // The last one, so that no field of the caller replaces it.
            message = {
                const MESSAGE: &str = $crate::_private::fixed_message($message);
                MESSAGE
            },
        )
    };
}
