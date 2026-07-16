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
    match signal(SignalKind::terminate()) {
        Ok(mut stream) => {
            stream.recv().await;
        }
        Err(e) => {
            // Failing to install the SIGTERM handler shouldn't crash the
            // process — fall back to waiting forever, same as the
            // non-unix branch; Ctrl-C / the broadcast channel still work.
            tracing::error!("Failed to install SIGTERM handler: {}", e);
            std::future::pending::<()>().await
        }
    }
}

#[cfg(not(unix))]
async fn wait_sigterm() {
    // On Windows: just wait forever (Ctrl-C handles shutdown)
    std::future::pending::<()>().await
}
