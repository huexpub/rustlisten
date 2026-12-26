pub mod library;
pub mod mcp;
pub mod music;
pub mod setup;

use axum::Router;

use crate::db::Database;
use crate::mediago::{MediaGoMcpClient, MediaGoRestClient};

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub mediago: MediaGoRestClient,
    pub mcp: MediaGoMcpClient,
}

pub fn api_router(state: AppState) -> Router {
    Router::new()
        .nest("/setup", setup::router())
        .nest("/music", music::router())
        .nest("/library", library::router())
        .nest("/mcp", mcp::router())
        .with_state(state)
}
