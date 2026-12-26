use std::collections::HashMap;

use axum::{
    body::Body,
    extract::{Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::Response,
    routing::{get, post},
    Json, Router,
};
use reqwest::Method;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::db::TrackBinding;
use crate::error::{AppError, AppResult};
use crate::matcher::{extract_tracks, make_track_key, score_candidate, NormalizedTrack};
use crate::routes::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/sources", get(list_sources))
        .route("/charts", get(get_charts))
        .route("/playlists/square", get(get_playlist_square))
        .route("/playlists/search", get(search_playlists))
        .route("/playlists/detail", get(get_playlist_detail))
        .route("/search", get(search_tracks))
        .route("/lyric", get(get_lyric))
        .route("/resolve", post(resolve_track))
        .route("/bind", post(bind_track_source))
        .route("/stream", get(stream_audio))
}

async fn list_sources(State(state): State<AppState>) -> AppResult<Json<Value>> {
    let data = state
        .mediago
        .request_json(Method::GET, "/api/music/sources", &[], None)
        .await?;
    Ok(Json(json!({ "ok": true, "data": data })))
}

async fn get_charts(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Value>> {
    let refresh = params.get("refresh").map(|v| v == "1").unwrap_or(false);
    let forward: Vec<(String, String)> = params
        .iter()
        .filter(|(k, _)| k.as_str() != "refresh")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    let cache_key = format!("charts:{}", stable_query_key(&forward));
    let cfg = state.mediago.get_config().await;

    if !refresh {
        if let Ok(Some((cached, updated_at))) = state.db.get_snapshot(&cache_key) {
            return Ok(Json(json!({
                "ok": true,
                "from_cache": true,
                "updated_at": updated_at,
                "tracks": extract_tracks(&cached),
                "raw": cached,
            })));
        }
    }

    let raw = state
        .mediago
        .request_json(Method::GET, "/api/music/charts", &forward, None)
        .await?;

    if cfg.auto_cache_metadata {
        let title = params
            .get("source")
            .map(|s| format!("排行榜 ({s})"))
            .unwrap_or_else(|| "音乐排行榜".into());
        let _ = state
            .db
            .save_snapshot(&cache_key, "chart", &title, "", "", &raw);
    }

    Ok(Json(json!({
        "ok": true,
        "from_cache": false,
        "tracks": extract_tracks(&raw),
        "raw": raw,
    })))
}

async fn get_playlist_square(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Value>> {
    let refresh = params.get("refresh").map(|v| v == "1").unwrap_or(false);
    let forward: Vec<(String, String)> = params
        .iter()
        .filter(|(k, _)| k.as_str() != "refresh")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    let cache_key = format!("square:{}", stable_query_key(&forward));
    let cfg = state.mediago.get_config().await;

    if !refresh {
        if let Ok(Some((cached, updated_at))) = state.db.get_snapshot(&cache_key) {
            return Ok(Json(json!({
                "ok": true,
                "from_cache": true,
                "updated_at": updated_at,
                "raw": cached,
            })));
        }
    }

    let raw = state
        .mediago
        .request_json(Method::GET, "/api/music/playlists/square", &forward, None)
        .await?;

    if cfg.auto_cache_metadata {
        let _ = state
            .db
            .save_snapshot(&cache_key, "square", "歌单广场", "", "", &raw);
    }

    Ok(Json(json!({
        "ok": true,
        "from_cache": false,
        "raw": raw,
    })))
}

async fn search_playlists(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Value>> {
    let forward: Vec<(String, String)> = params.into_iter().collect();
    let raw = state
        .mediago
        .request_json(Method::GET, "/api/music/playlists/search", &forward, None)
        .await?;
    Ok(Json(json!({ "ok": true, "raw": raw })))
}

async fn get_playlist_detail(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Value>> {
    let refresh = params.get("refresh").map(|v| v == "1").unwrap_or(false);
    let forward: Vec<(String, String)> = params
        .iter()
        .filter(|(k, _)| k.as_str() != "refresh")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    let cache_key = format!("playlist:{}", stable_query_key(&forward));
    let cfg = state.mediago.get_config().await;

    if !refresh {
        if let Ok(Some((cached, updated_at))) = state.db.get_snapshot(&cache_key) {
            return Ok(Json(json!({
                "ok": true,
                "from_cache": true,
                "updated_at": updated_at,
                "tracks": extract_tracks(&cached),
                "raw": cached,
            })));
        }
    }

    let raw = state
        .mediago
        .request_json(Method::GET, "/api/music/playlists/detail", &forward, None)
        .await?;

    if cfg.auto_cache_metadata {
        let title = raw
            .get("name")
            .or_else(|| raw.get("title"))
            .and_then(|v| v.as_str())
            .unwrap_or("歌单详情");
        let cover = raw
            .get("cover")
            .or_else(|| raw.get("pic"))
            .or_else(|| raw.get("cover_url"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let source = params.get("source").map(String::as_str).unwrap_or("");
        let _ = state
            .db
            .save_snapshot(&cache_key, "playlist", title, cover, source, &raw);
    }

    Ok(Json(json!({
        "ok": true,
        "from_cache": false,
        "tracks": extract_tracks(&raw),
        "raw": raw,
    })))
}

async fn search_tracks(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Value>> {
    let mut forward: Vec<(String, String)> = params.clone().into_iter().collect();
    // MediaGo may accept `q` or `kw` or `keyword`; mirror `q` if only one is passed
    if let Some(q) = params.get("q") {
        if !params.contains_key("kw") {
            forward.push(("kw".into(), q.clone()));
        }
    }

    let raw = state
        .mediago
        .request_json(Method::GET, "/api/music/search", &forward, None)
        .await?;

    Ok(Json(json!({
        "ok": true,
        "tracks": extract_tracks(&raw),
        "raw": raw,
    })))
}

async fn get_lyric(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<Value>> {
    let source = params.get("source").cloned().unwrap_or_default();
    let id = params
        .get("id")
        .or_else(|| params.get("songmid"))
        .cloned()
        .unwrap_or_default();
    let name = params.get("name").cloned().unwrap_or_default();
    let singer = params.get("singer").cloned().unwrap_or_default();
    let refresh = params.get("refresh").map(|v| v == "1").unwrap_or(false);

    let cache_key = format!(
        "lyric:{}",
        make_track_key(&source, &id, &name, &singer)
    );

    if !refresh {
        if let Ok(Some((cached, _))) = state.db.get_snapshot(&cache_key) {
            return Ok(Json(json!({
                "ok": true,
                "from_cache": true,
                "lyric": cached.get("lyric").and_then(|v| v.as_str()).unwrap_or(""),
                "tlyric": cached.get("tlyric").and_then(|v| v.as_str()).unwrap_or(""),
                "lyric_source": cached.get("lyric_source").and_then(|v| v.as_str()).unwrap_or("本地缓存"),
            })));
        }
    }

    // 1. Try MediaGo /api/music/lyric first
    let forward: Vec<(String, String)> = params
        .iter()
        .filter(|(k, _)| k.as_str() != "refresh")
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    if let Ok(raw) = state
        .mediago
        .request_json(Method::GET, "/api/music/lyric", &forward, None)
        .await
    {
        if let Some((lyric, tlyric)) = crate::lyrics::extract_mediago_lyric(&raw) {
            let payload = json!({
                "lyric": lyric,
                "tlyric": tlyric,
                "lyric_source": "MediaGo",
            });
            let _ = state
                .db
                .save_snapshot(&cache_key, "lyric", &name, "", &source, &payload);
            return Ok(Json(json!({
                "ok": true,
                "from_cache": false,
                "lyric": payload["lyric"],
                "tlyric": payload["tlyric"],
                "lyric_source": "MediaGo",
            })));
        }
    }

    // 2. Automatic fallback: Netease direct / LRCLIB / Netease search
    if !name.trim().is_empty() {
        if let Some(found) =
            crate::lyrics::fetch_fallback_lyric(&source, &id, &name, &singer).await
        {
            let payload = json!({
                "lyric": found.lyric,
                "tlyric": found.tlyric,
                "lyric_source": found.lyric_source,
            });
            let _ = state
                .db
                .save_snapshot(&cache_key, "lyric", &name, "", &source, &payload);
            return Ok(Json(json!({
                "ok": true,
                "from_cache": false,
                "lyric": found.lyric,
                "tlyric": found.tlyric,
                "lyric_source": found.lyric_source,
            })));
        }
    }

    Ok(Json(json!({
        "ok": true,
        "from_cache": false,
        "lyric": "",
        "tlyric": "",
        "lyric_source": "",
    })))
}

#[derive(Debug, Deserialize)]
struct ResolveTrackRequest {
    #[serde(default)]
    track_key: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    songmid: String,
    #[serde(default)]
    source: String,
    name: String,
    #[serde(default)]
    singer: String,
    #[serde(default)]
    album_name: String,
    #[serde(default)]
    cover_url: String,
    #[serde(default)]
    duration_sec: Option<i64>,
    #[serde(default)]
    quality: Option<String>,
    #[serde(default)]
    skip_binding: bool,
    #[serde(default)]
    raw: Option<Value>,
}

async fn resolve_track(
    State(state): State<AppState>,
    Json(req): Json<ResolveTrackRequest>,
) -> AppResult<Json<Value>> {
    let cfg = state.mediago.get_config().await;
    let quality = req
        .quality
        .clone()
        .filter(|q| !q.is_empty())
        .unwrap_or_else(|| {
            if cfg.default_quality.is_empty() {
                "320k".into()
            } else {
                cfg.default_quality.clone()
            }
        });

    let track_key = if !req.track_key.is_empty() {
        req.track_key.clone()
    } else {
        make_track_key(&req.source, &req.id, &req.name, &req.singer)
    };

    // Record play history
    let _ = state.db.record_history(
        &track_key,
        &json!({
            "track_key": track_key,
            "id": req.id,
            "songmid": req.songmid,
            "source": req.source,
            "name": req.name,
            "singer": req.singer,
            "album_name": req.album_name,
            "cover_url": req.cover_url,
            "duration_sec": req.duration_sec,
            "raw": req.raw,
        }),
    );

    let mut last_diag = String::new();

    // 1. Try existing bound source first (if not skipped)
    if !req.skip_binding {
        if let Ok(Some(binding)) = state.db.get_track_binding(&track_key) {
            match try_mediago_url(
                &state,
                &binding.bound_source,
                &binding.bound_id,
                &binding.bound_songmid,
                &binding.bound_name,
                &binding.bound_singer,
                &quality,
                None,
            )
            .await
            {
                Ok(resolved) => {
                    return Ok(Json(build_resolve_response(
                        &track_key,
                        &binding.bound_source,
                        &binding.bound_songmid,
                        &binding.bound_id,
                        resolved,
                        true,
                    )));
                }
                Err(e) => last_diag = e,
            }
        }
    }

    // 2. Try original track directly on MediaGo /api/music/url
    if !req.source.is_empty() && (!req.songmid.is_empty() || !req.id.is_empty()) {
        match try_mediago_url(
            &state,
            &req.source,
            &req.id,
            &req.songmid,
            &req.name,
            &req.singer,
            &quality,
            req.raw.as_ref(),
        )
        .await
        {
            Ok(resolved) => {
                return Ok(Json(build_resolve_response(
                    &track_key,
                    &req.source,
                    if req.songmid.is_empty() {
                        &req.id
                    } else {
                        &req.songmid
                    },
                    &req.id,
                    resolved,
                    false,
                )));
            }
            Err(e) => last_diag = e,
        }
    }

    // 3. Fallback: search MediaGo across enabled sources & pick best playable match
    let query_str = if req.singer.is_empty() {
        req.name.clone()
    } else {
        format!("{} {}", req.name, req.singer)
    };
    let search_raw = state
        .mediago
        .request_json(
            Method::GET,
            "/api/music/search",
            &[("q".into(), query_str.clone()), ("kw".into(), query_str)],
            None,
        )
        .await?;

    let mut candidates = extract_tracks(&search_raw);
    candidates.sort_by(|a, b| {
        let sa = score_candidate(&req.name, &req.singer, req.duration_sec, a);
        let sb = score_candidate(&req.name, &req.singer, req.duration_sec, b);
        sb.cmp(&sa)
    });

    for cand in candidates.into_iter().take(4) {
        match try_mediago_url(
            &state,
            &cand.source,
            &cand.id,
            &cand.songmid,
            &cand.name,
            &cand.singer,
            &quality,
            cand.raw.as_ref(),
        )
        .await
        {
            Ok(resolved) => {
                // Persist automatic match binding
                let _ = state.db.save_track_binding(&TrackBinding {
                    track_key: track_key.clone(),
                    title: req.name.clone(),
                    artist: req.singer.clone(),
                    bound_source: cand.source.clone(),
                    bound_songmid: cand.songmid.clone(),
                    bound_id: cand.id.clone(),
                    bound_name: cand.name.clone(),
                    bound_singer: cand.singer.clone(),
                    bound_album: cand.album_name.clone(),
                    duration_sec: cand.duration_sec,
                    updated_at: String::new(),
                });

                return Ok(Json(build_resolve_response(
                    &track_key,
                    &cand.source,
                    &cand.songmid,
                    &cand.id,
                    resolved,
                    false,
                )));
            }
            Err(e) => last_diag = e,
        }
    }

    let detail = if last_diag.is_empty() {
        String::new()
    } else {
        format!("（详情：{last_diag}）")
    };
    Err(AppError::NotFound(format!(
        "在 MediaGo 音乐源中未能解析到《{}》的可播放地址{detail}",
        req.name
    )))
}

#[derive(Debug, Deserialize)]
struct BindTrackRequest {
    track_key: String,
    title: String,
    #[serde(default)]
    artist: String,
    candidate: NormalizedTrack,
}

async fn bind_track_source(
    State(state): State<AppState>,
    Json(req): Json<BindTrackRequest>,
) -> AppResult<Json<Value>> {
    let binding = TrackBinding {
        track_key: req.track_key,
        title: req.title,
        artist: req.artist,
        bound_source: req.candidate.source,
        bound_songmid: req.candidate.songmid,
        bound_id: req.candidate.id,
        bound_name: req.candidate.name,
        bound_singer: req.candidate.singer,
        bound_album: req.candidate.album_name,
        duration_sec: req.candidate.duration_sec,
        updated_at: String::new(),
    };
    state.db.save_track_binding(&binding)?;
    Ok(Json(json!({ "ok": true, "binding": binding })))
}

async fn stream_audio(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Response> {
    let range_header = headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok());

    let upstream = if let Some(direct_url) = params.get("url").filter(|u| !u.is_empty()) {
        if direct_url.starts_with("http://") || direct_url.starts_with("https://") {
            state.mediago.stream_direct_url(direct_url, range_header).await?
        } else {
            // Relative path on MediaGo (e.g. /api/music/stream?...)
            state
                .mediago
                .stream_audio(direct_url, &[], range_header)
                .await?
        }
    } else {
        let forward: Vec<(String, String)> = params.into_iter().collect();
        state
            .mediago
            .stream_audio("/api/music/stream", &forward, range_header)
            .await?
    };

    let status = StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::OK);
    let mut resp_builder = Response::builder().status(status);

    for header_name in [
        header::CONTENT_TYPE,
        header::CONTENT_LENGTH,
        header::CONTENT_RANGE,
        header::ACCEPT_RANGES,
    ] {
        if let Some(val) = upstream.headers().get(&header_name) {
            resp_builder = resp_builder.header(&header_name, val.clone());
        }
    }

    if upstream.headers().get(header::CONTENT_TYPE).is_none() {
        resp_builder = resp_builder.header(
            header::CONTENT_TYPE,
            HeaderValue::from_static("audio/mpeg"),
        );
    }

    let stream = upstream.bytes_stream();
    resp_builder
        .body(Body::from_stream(stream))
        .map_err(|e| AppError::Internal(format!("构建音频流响应失败: {e}")))
}

async fn try_mediago_url(
    state: &AppState,
    source: &str,
    id: &str,
    songmid: &str,
    name: &str,
    singer: &str,
    quality: &str,
    raw_track: Option<&Value>,
) -> Result<Value, String> {
    let mid = if songmid.is_empty() { id } else { songmid };

    let mut track_obj = match raw_track.and_then(|v| v.as_object()) {
        Some(map) => map.clone(),
        None => serde_json::Map::new(),
    };
    track_obj.insert("source".into(), json!(source));
    track_obj.insert("id".into(), json!(if id.is_empty() { mid } else { id }));
    track_obj.insert("songmid".into(), json!(mid));
    track_obj.insert("name".into(), json!(name));
    track_obj.insert("singer".into(), json!(singer));

    let mut payload_map = track_obj.clone();
    payload_map.insert("quality".into(), json!(quality));
    payload_map.insert("type".into(), json!(quality));
    payload_map.insert("track".into(), Value::Object(track_obj));

    let res = state
        .mediago
        .request_json(
            Method::POST,
            "/api/music/url",
            &[],
            Some(Value::Object(payload_map)),
        )
        .await
        .map_err(|e| e.to_string())?;

    if let Some(url) = extract_audio_url(&res) {
        if !url.is_empty() {
            return Ok(res);
        }
    }

    let preview: String = res.to_string().chars().take(240).collect();
    Err(format!("/api/music/url 未返回音频链接，原始响应: {preview}"))
}

fn extract_audio_url(val: &Value) -> Option<String> {
    const KEYS: &[&str] = &[
        "url",
        "stream_url",
        "streamUrl",
        "play_url",
        "playUrl",
        "proxy_url",
        "proxyUrl",
        "audio_url",
        "audioUrl",
        "src",
    ];
    for key in KEYS {
        if let Some(s) = val.get(*key).and_then(|v| v.as_str()) {
            if !s.trim().is_empty() {
                return Some(s.trim().to_string());
            }
        }
    }
    for container in ["data", "result"] {
        if let Some(sub) = val.get(container) {
            if let Some(s) = sub.as_str() {
                if s.starts_with("http://") || s.starts_with("https://") || s.starts_with('/') {
                    return Some(s.trim().to_string());
                }
            }
            for key in KEYS {
                if let Some(s) = sub.get(*key).and_then(|v| v.as_str()) {
                    if !s.trim().is_empty() {
                        return Some(s.trim().to_string());
                    }
                }
            }
        }
    }
    None
}

fn build_resolve_response(
    track_key: &str,
    matched_source: &str,
    matched_songmid: &str,
    matched_id: &str,
    raw: Value,
    from_binding: bool,
) -> Value {
    let direct_url = extract_audio_url(&raw).unwrap_or_default();
    let encoded = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("url", &direct_url)
        .finish();
    let proxy_url = format!("/api/music/stream?{encoded}");

    json!({
        "ok": true,
        "track_key": track_key,
        "matched_source": matched_source,
        "matched_songmid": matched_songmid,
        "matched_id": matched_id,
        "from_binding": from_binding,
        "stream_url": proxy_url,
        "direct_url": direct_url,
        "raw": raw,
    })
}

fn stable_query_key(pairs: &[(String, String)]) -> String {
    let mut sorted = pairs.to_vec();
    sorted.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    sorted
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}
