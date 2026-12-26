use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::AppResult;
use crate::routes::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/tools", get(list_tools))
        .route("/sources", get(music_sources))
        .route("/doctor", get(system_doctor))
        .route("/clouddrive", get(clouddrive_search))
}

async fn list_tools(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let cfg = state.mediago.get_config().await;
    let res = state.mcp.list_tools(&cfg).await?;
    Ok(Json(json!({ "ok": true, "data": res })))
}

async fn music_sources(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let cfg = state.mediago.get_config().await;
    let res = state
        .mcp
        .call_tool(&cfg, "mediago_music_sources", json!({}))
        .await?;
    Ok(Json(json!({ "ok": true, "data": res })))
}

async fn system_doctor(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let cfg = state.mediago.get_config().await;
    let res = state
        .mcp
        .call_tool(&cfg, "mediago_system_doctor", json!({}))
        .await?;
    Ok(Json(json!({ "ok": true, "data": res })))
}

#[derive(Deserialize)]
struct CloudDriveQuery {
    kw: String,
    provider: Option<String>,
    limit: Option<u32>,
}

async fn clouddrive_search(
    State(state): State<AppState>,
    Query(q): Query<CloudDriveQuery>,
) -> AppResult<Json<Value>> {
    let cfg = state.mediago.get_config().await;
    let mut args = json!({
        "kw": q.kw,
        "limit": q.limit.unwrap_or(15),
    });
    if let Some(p) = q.provider.filter(|s| !s.is_empty()) {
        args["provider"] = json!(p);
    }
    let res = state
        .mcp
        .call_tool(&cfg, "mediago_clouddrive_search", args)
        .await?;
    Ok(Json(json!({ "ok": true, "data": res })))
}
