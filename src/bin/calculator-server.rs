//! HTTP API server. Run with: cargo run --features server --bin calculator-server
//!
//! Listens on `BIND_ADDR` (default `127.0.0.1:3000`). Put a reverse proxy
//! (nginx) in front of it for TLS instead of exposing the port directly.

use tokio::net::TcpListener;

const DEFAULT_BIND_ADDR: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| DEFAULT_BIND_ADDR.to_string());
    let listener = TcpListener::bind(&addr).await?;
    println!(
        "token_calculator API v{} listening on http://{}",
        env!("CARGO_PKG_VERSION"),
        listener.local_addr()?
    );

    axum::serve(listener, token_calculator::server::app())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    println!("shut down cleanly");
    Ok(())
}

/// Resolves on Ctrl-C, or on SIGTERM (what `systemctl stop` sends).
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.expect("failed to listen for Ctrl-C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
