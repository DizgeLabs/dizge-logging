fn main() {
    let error = "12a".parse::<u8>().unwrap_err();
    dizge_logging::error!(
        "media.resize.failed",
        exception = dizge_logging::exception_of(&error),
        "Resize failed"
    );
}
