use std::net::SocketAddr;
use std::path::PathBuf;

use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("rustlisten_server=info,tower_http=info")),
        )
        .init();

    let port: u16 = std::env::var("RUSTLISTEN_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);
    let host = std::env::var("RUSTLISTEN_HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));

    let db_path = std::env::var("RUSTLISTEN_DB")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./data/rustlisten.db"));

    let web_dist = std::env::var("RUSTLISTEN_WEB_DIST")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let cwd_dist = PathBuf::from("./web/dist");
            if cwd_dist.exists() {
                cwd_dist
            } else if let Some(dir) = &exe_dir {
                dir.join("web").join("dist")
            } else {
                cwd_dist
            }
        });

    let app = rustlisten_server::build_app(db_path, Some(web_dist))?;
    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    tracing::info!("RustListen server listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
