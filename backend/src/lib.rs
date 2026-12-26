pub mod config;
pub mod db;
pub mod error;
pub mod lyrics;
pub mod matcher;
pub mod mediago;
pub mod routes;

use std::net::SocketAddr;
use std::path::PathBuf;

use axum::{routing::get, Json, Router};
use serde_json::json;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::db::Database;
use crate::mediago::{MediaGoMcpClient, MediaGoRestClient};
use crate::routes::AppState;

/// Build the Axum router with API endpoints and optional static web directory.
pub fn build_app(
    db_path: PathBuf,
    web_dist: Option<PathBuf>,
) -> Result<Router, Box<dyn std::error::Error + Send + Sync>> {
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

    if let Some(dist) = web_dist {
        if dist.exists() {
            let index_file = dist.join("index.html");
            tracing::info!("Serving Vue frontend from {}", dist.display());
            app = app.fallback_service(
                ServeDir::new(&dist).not_found_service(ServeFile::new(index_file)),
            );
        }
    }

    Ok(app)
}

/// Spawn the backend API server on a random free loopback port (for embedded Tauri desktop/mobile apps).
pub async fn spawn_embedded_api(
    db_path: PathBuf,
) -> Result<SocketAddr, Box<dyn std::error::Error + Send + Sync>> {
    let app = build_app(db_path, None)?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            tracing::error!("Embedded API server exited with error: {e}");
        }
    });
    Ok(addr)
}
