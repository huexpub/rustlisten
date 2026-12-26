mod config;
mod db;
mod error;
mod matcher;
mod mediago;
mod routes;

use std::net::SocketAddr;
use std::path::PathBuf;

use axum::{routing::get, Json, Router};
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use crate::db::Database;
use crate::mediago::{MediaGoMcpClient, MediaGoRestClient};
use crate::routes::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    let db = Database::open(&db_path)?;
    let initial_cfg = db.load_config()?;
    let mediago = MediaGoRestClient::new(initial_cfg)?;
    let mcp = MediaGoMcpClient::new()?;

    let state = AppState { db, mediago, mcp };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let mut app = Router::new()
        .route("/healthz", get(|| async { Json(json!({ "status": "ok" })) }))
        .nest("/api", routes::api_router(state))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    if web_dist.exists() {
        let index_file = web_dist.join("index.html");
        tracing::info!("Serving Vue frontend from {}", web_dist.display());
        app = app.fallback_service(
            ServeDir::new(&web_dist).not_found_service(ServeFile::new(index_file)),
        );
    } else {
        tracing::info!(
            "Frontend dist directory {} not found; running in API-only mode",
            web_dist.display()
        );
    }

    let addr: SocketAddr = format!("{host}:{port}").parse()?;
    tracing::info!("RustListen server listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
