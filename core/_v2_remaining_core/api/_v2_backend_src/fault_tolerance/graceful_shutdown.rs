use tokio::signal;
use tokio::sync::broadcast;

pub async fn wait_for_signal(mut shutdown_rx: broadcast::Receiver<()>) {
    tokio::select! {
        _ = signal::ctrl_c() => {
            tracing::info!("SIGINT received — initiating graceful shutdown");
        }
        _ = wait_sigterm() => {
            tracing::info!("SIGTERM received — initiating graceful shutdown");
        }
        _ = shutdown_rx.recv() => {
            tracing::info!("Shutdown signal received");
        }
    }
}

#[cfg(unix)]
async fn wait_sigterm() {
    use tokio::signal::unix::{signal, SignalKind};
    let mut stream = signal(SignalKind::terminate()).unwrap();
    stream.recv().await;
}

#[cfg(not(unix))]
async fn wait_sigterm() {
    // On Windows: just wait forever (Ctrl-C handles shutdown)
    std::future::pending::<()>().await
}
