use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};

use crate::config::{normalize_base_url, MediaGoConfig, UpdateMediaGoConfigRequest};
use crate::error::AppResult;
use crate::mediago::MediaGoRestClient;
use crate::routes::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/status", get(get_status))
        .route("/config", get(get_config).post(update_config))
        .route("/test", post(test_connection))
}

async fn get_status(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let cfg = state.mediago.get_config().await;
    Ok(Json(json!({
        "ok": true,
        "configured": cfg.is_configured(),
        "config": cfg.to_public_view(),
    })))
}

async fn get_config(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let cfg = state.mediago.get_config().await;
    Ok(Json(json!({
        "ok": true,
        "config": cfg.to_public_view(),
    })))
}

async fn update_config(
    State(state): State<AppState>,
    Json(req): Json<UpdateMediaGoConfigRequest>,
) -> AppResult<Json<Value>> {
    let existing = state.mediago.get_config().await;
    let base_url = normalize_base_url(&req.base_url)?;

    let password = if req.clear_password {
        String::new()
    } else if let Some(p) = req.password.filter(|s| !s.is_empty()) {
        p
    } else {
        existing.password
    };

    let mcp_token = if req.clear_mcp_token {
        String::new()
    } else if let Some(t) = req.mcp_token.filter(|s| !s.trim().is_empty()) {
        t.trim().to_string()
    } else {
        existing.mcp_token
    };

    let new_cfg = MediaGoConfig {
        base_url,
        username: req.username.trim().to_string(),
        password,
        mcp_token,
        default_quality: req
            .default_quality
            .filter(|q| !q.trim().is_empty())
            .unwrap_or_else(|| {
                if existing.default_quality.is_empty() {
                    "320k".into()
                } else {
                    existing.default_quality
                }
            }),
        auto_cache_metadata: req
            .auto_cache_metadata
            .unwrap_or(existing.auto_cache_metadata),
    };

    state.db.save_config(&new_cfg)?;
    state.mediago.reload(new_cfg.clone()).await?;

    Ok(Json(json!({
        "ok": true,
        "config": new_cfg.to_public_view(),
    })))
}

async fn test_connection(
    State(state): State<AppState>,
    Json(req): Json<UpdateMediaGoConfigRequest>,
) -> AppResult<Json<Value>> {
    let existing = state.mediago.get_config().await;
    let base_url = normalize_base_url(&req.base_url)?;

    let password = if req.clear_password {
        String::new()
    } else if let Some(p) = req.password.filter(|s| !s.is_empty()) {
        p
    } else {
        existing.password
    };

    let mcp_token = if req.clear_mcp_token {
        String::new()
    } else if let Some(t) = req.mcp_token.filter(|s| !s.trim().is_empty()) {
        t.trim().to_string()
    } else {
        existing.mcp_token
    };

    let candidate = MediaGoConfig {
        base_url,
        username: req.username.trim().to_string(),
        password,
        mcp_token: mcp_token.clone(),
        default_quality: req.default_quality.unwrap_or_else(|| "320k".into()),
        auto_cache_metadata: req.auto_cache_metadata.unwrap_or(true),
    };

    let rest_report = MediaGoRestClient::test_candidate(&candidate).await?;

    let mcp_report = if !mcp_token.is_empty() {
        match state.mcp.ping(&candidate).await {
            Ok(_) => {
                let sources = state
                    .mcp
                    .call_tool(&candidate, "mediago_music_sources", json!({}))
                    .await
                    .ok();
                json!({ "ok": true, "sources": sources })
            }
            Err(e) => json!({ "ok": false, "error": e.to_string() }),
        }
    } else {
        json!({ "ok": false, "skipped": true, "reason": "未填写 MCP Token（可选）" })
    };

    Ok(Json(json!({
        "ok": true,
        "rest": rest_report,
        "mcp": mcp_report,
    })))
}
