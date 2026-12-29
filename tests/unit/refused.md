# Calls that do not compile

The right call, and then the same call with one mistake at a time.

```
let id = "104233";
dizge_logging::info!("media.image.resized", image.id = id, "Image resized");
```

No event name:

```compile_fail
let id = "104233";
dizge_logging::info!(image.id = id, "Image resized");
```

An event name of two parts:

```compile_fail
let id = "104233";
dizge_logging::info!("media.resized", image.id = id, "Image resized");
```

A value in the message:

```compile_fail
let id = "104233";
dizge_logging::info!("media.image.resized", image.id = id, "Image resized: {id}");
```

`?`, which writes everything a value holds:

```compile_fail
let id = "104233";
dizge_logging::info!("media.image.resized", image.id = ?id, "Image resized");
```