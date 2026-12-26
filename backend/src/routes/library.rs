use axum::{
    extract::{Path, Query, State},
    routing::{delete, get},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::error::{AppError, AppResult};
use crate::routes::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/playlists", get(list_playlists).post(create_playlist))
        .route("/playlists/{id}", delete(delete_playlist))
        .route(
            "/playlists/{id}/tracks",
            get(get_playlist_tracks).post(add_playlist_track),
        )
        .route(
            "/playlists/{id}/tracks/{track_key}",
            delete(remove_playlist_track),
        )
        .route("/snapshots", get(list_snapshots).post(save_snapshot))
        .route("/snapshots/{cache_key}", get(get_snapshot).delete(delete_snapshot))
        .route("/history", get(list_history))
}

async fn list_playlists(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let playlists = state.db.list_user_playlists()?;
    Ok(Json(json!({ "ok": true, "playlists": playlists })))
}

#[derive(Deserialize)]
struct CreatePlaylistRequest {
    title: String,
    #[serde(default)]
    cover_url: String,
    #[serde(default)]
    description: String,
}

async fn create_playlist(
    State(state): State<AppState>,
    Json(req): Json<CreatePlaylistRequest>,
) -> AppResult<Json<Value>> {
    let title = req.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("歌单名称不能为空".into()));
    }
    let pl = state
        .db
        .create_user_playlist(title, &req.cover_url, &req.description)?;
    Ok(Json(json!({ "ok": true, "playlist": pl })))
}

async fn delete_playlist(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    state.db.delete_user_playlist(&id)?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_playlist_tracks(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let tracks = state.db.get_user_playlist_tracks(&id)?;
    Ok(Json(json!({ "ok": true, "tracks": tracks })))
}

#[derive(Deserialize)]
struct AddTrackRequest {
    track_key: String,
    track: Value,
}

async fn add_playlist_track(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<AddTrackRequest>,
) -> AppResult<Json<Value>> {
    state
        .db
        .add_track_to_playlist(&id, &req.track_key, &req.track)?;
    Ok(Json(json!({ "ok": true })))
}

async fn remove_playlist_track(
    State(state): State<AppState>,
    Path((id, track_key)): Path<(String, String)>,
) -> AppResult<Json<Value>> {
    state.db.remove_track_from_playlist(&id, &track_key)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct SnapshotQuery {
    kind: Option<String>,
}

async fn list_snapshots(
    State(state): State<AppState>,
    Query(q): Query<SnapshotQuery>,
) -> AppResult<Json<Value>> {
    let items = state.db.list_snapshots(q.kind.as_deref())?;
    Ok(Json(json!({ "ok": true, "snapshots": items })))
}

#[derive(Deserialize)]
struct SaveSnapshotRequest {
    cache_key: String,
    kind: String,
    title: String,
    #[serde(default)]
    cover_url: String,
    #[serde(default)]
    source: String,
    payload: Value,
}

async fn save_snapshot(
    State(state): State<AppState>,
    Json(req): Json<SaveSnapshotRequest>,
) -> AppResult<Json<Value>> {
    state.db.save_snapshot(
        &req.cache_key,
        &req.kind,
        &req.title,
        &req.cover_url,
        &req.source,
        &req.payload,
    )?;
    Ok(Json(json!({ "ok": true })))
}

async fn get_snapshot(
    State(state): State<AppState>,
    Path(cache_key): Path<String>,
) -> AppResult<Json<Value>> {
    match state.db.get_snapshot(&cache_key)? {
        Some((payload, updated_at)) => Ok(Json(json!({
            "ok": true,
            "updated_at": updated_at,
            "payload": payload,
        }))),
        None => Err(AppError::NotFound("快照不存在".into())),
    }
}

async fn delete_snapshot(
    State(state): State<AppState>,
    Path(cache_key): Path<String>,
) -> AppResult<Json<Value>> {
    state.db.delete_snapshot(&cache_key)?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct HistoryQuery {
    limit: Option<i64>,
}

async fn list_history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
) -> AppResult<Json<Value>> {
    let items = state.db.list_history(q.limit.unwrap_or(100))?;
    Ok(Json(json!({ "ok": true, "items": items })))
}
