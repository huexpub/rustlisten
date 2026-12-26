use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Normalized track structure used across RustListen backend and Vue frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedTrack {
    pub track_key: String,
    pub id: String,
    pub songmid: String,
    pub source: String,
    pub name: String,
    pub singer: String,
    pub album_name: String,
    pub cover_url: String,
    pub interval: String,
    pub duration_sec: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw: Option<Value>,
}

impl NormalizedTrack {
    /// Extract a normalized track defensively from MediaGo's MusicTrack JSON
    /// (handles both MediaGo / LX Music field names and Listen 1 style aliases).
    pub fn from_json(v: &Value) -> Option<Self> {
        let name = first_str(v, &["name", "title", "songname"])?;
        let singer = first_str(v, &["singer", "artist", "artists", "author"])
            .unwrap_or_else(|| "未知歌手".to_string());
        let source = first_str(v, &["source", "platform"]).unwrap_or_else(|| "mediago".to_string());
        let songmid = first_str(v, &["songmid", "mid", "id", "hash"]).unwrap_or_default();
        let id = first_str(v, &["id", "songmid", "mid"]).unwrap_or_else(|| songmid.clone());
        let album_name = first_str(v, &["albumName", "album_name", "album"]).unwrap_or_default();
        let cover_url =
            first_str(v, &["pic", "img", "cover_url", "coverImgUrl", "img_url", "cover"])
                .unwrap_or_default();
        let interval = first_str(v, &["interval", "duration_str"]).unwrap_or_default();
        let duration_sec = v
            .get("duration_sec")
            .or_else(|| v.get("duration"))
            .and_then(|d| d.as_i64());

        let track_key = make_track_key(&source, &id, &name, &singer);

        Some(Self {
            track_key,
            id,
            songmid,
            source,
            name,
            singer,
            album_name,
            cover_url,
            interval,
            duration_sec,
            raw: Some(v.clone()),
        })
    }
}

pub fn make_track_key(source: &str, id: &str, name: &str, singer: &str) -> String {
    if !id.is_empty() {
        format!("{}:{}", source.to_lowercase(), id)
    } else {
        format!(
            "meta:{}:{}",
            normalize_text(name),
            normalize_text(singer)
        )
    }
}

/// Score a candidate MediaGo track against a desired (title, artist, duration_sec).
/// Higher score = better match.
pub fn score_candidate(
    target_title: &str,
    target_artist: &str,
    target_duration: Option<i64>,
    candidate: &NormalizedTrack,
) -> i32 {
    let mut score = 0;
    let tt = normalize_text(target_title);
    let ta = normalize_text(target_artist);
    let ct = normalize_text(&candidate.name);
    let ca = normalize_text(&candidate.singer);

    if ct == tt {
        score += 60;
    } else if ct.contains(&tt) || tt.contains(&ct) {
        score += 35;
    }

    if !ta.is_empty() {
        if ca == ta {
            score += 40;
        } else if ca.contains(&ta) || ta.contains(&ca) {
            score += 25;
        }
    }

    if let (Some(td), Some(cd)) = (target_duration, candidate.duration_sec) {
        let diff = (td - cd).abs();
        if diff <= 3 {
            score += 20;
        } else if diff <= 10 {
            score += 10;
        } else if diff > 30 {
            score -= 15;
        }
    }

    // Penalize covers / DJ / remix unless target also asks for them
    for tag in ["dj", "remix", "伴奏", "翻唱", "live"] {
        if ct.contains(tag) && !tt.contains(tag) {
            score -= 15;
        }
    }

    score
}

/// Extract track array from varied MediaGo response shapes (`items`, `list`, `tracks`, `data.items`, etc.)
pub fn extract_tracks(payload: &Value) -> Vec<NormalizedTrack> {
    let candidates = payload
        .get("items")
        .or_else(|| payload.get("tracks"))
        .or_else(|| payload.get("list"))
        .or_else(|| payload.get("result"))
        .or_else(|| payload.get("data").and_then(|d| d.get("items")))
        .or_else(|| payload.get("data").and_then(|d| d.get("tracks")))
        .or_else(|| payload.get("data").and_then(|d| d.get("list")))
        .and_then(|v| v.as_array());

    match candidates {
        Some(arr) => arr.iter().filter_map(NormalizedTrack::from_json).collect(),
        None => Vec::new(),
    }
}

fn first_str(v: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(val) = v.get(*key) {
            if let Some(s) = val.as_str() {
                let t = s.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            } else if val.is_number() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn normalize_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(c))
        .collect()
}
