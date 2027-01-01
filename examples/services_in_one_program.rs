use dizge_logging::{
    AlreadyConfigured, Environment, Instrument, LogLevel, LoggingConfig, configure, info, service,
};
use tokio::task::yield_now;

async fn run_storage() {
    info!("media.storage.opened", "Storage opened");
    yield_now().await;
    info!("media.storage.closed", "Storage closed");
}

async fn run_resizer() {
    info!("media.resizer.started", "Resizer waits for images");
    yield_now().await;
    info!("media.resizer.stopped", "Resizer stopped");
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), AlreadyConfigured> {
    configure(&LoggingConfig {
        service_name: "media-desktop".into(),
        service_version: "1.2.0".into(),
        environment: Environment::Development,
        level: LogLevel::Info,
    })?;

    info!("media.desktop.started", "Program started");
    tokio::join!(
        run_storage().instrument(service("image-storage")),
        run_resizer().instrument(service("image-resizer")),
    );
    Ok(())
}
