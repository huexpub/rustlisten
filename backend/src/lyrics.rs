use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricResult {
    pub lyric: String,
    pub tlyric: String,
    pub lyric_source: String,
}

/// Extract (lyric, tlyric) defensively from MediaGo's `/api/music/lyric` JSON response.
pub fn extract_mediago_lyric(val: &Value) -> Option<(String, String)> {
    let lyric = find_non_empty_str(val, &["lyric", "lrc", "rawLrc", "syncedLyrics"])
        .or_else(|| {
            val.get("data")
                .and_then(|d| find_non_empty_str(d, &["lyric", "lrc", "rawLrc", "syncedLyrics"]))
        })
        .or_else(|| {
            val.get("lrc")
                .and_then(|l| l.get("lyric"))
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })?;

    let tlyric = find_non_empty_str(val, &["tlyric", "tlrc", "translatedLyric"])
        .or_else(|| {
            val.get("data")
                .and_then(|d| find_non_empty_str(d, &["tlyric", "tlrc", "translatedLyric"]))
        })
        .or_else(|| {
            val.get("tlyric")
                .and_then(|l| l.get("lyric"))
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_default();

    Some((lyric, tlyric))
}

/// Multi-source public lyric fallback:
/// 1. Netease Cloud Music direct lyric API (if `source == "wy"` and numeric ID)
/// 2. LRCLIB (`https://lrclib.net/api/search`) synced/plain lyrics
/// 3. Netease public search -> lyric API (great coverage for Chinese songs)
pub async fn fetch_fallback_lyric(
    source: &str,
    id: &str,
    name: &str,
    singer: &str,
) -> Option<LyricResult> {
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("RustListen/0.1 (https://github.com/huexpub/rustlisten)")
        .build()
        .ok()?;

    // 1. Direct Netease lyric API when source is `wy` / `netease`
    let numeric_id = id.trim_start_matches("wy_").trim_start_matches("ne_");
    if (source.eq_ignore_ascii_case("wy") || source.eq_ignore_ascii_case("netease"))
        && !numeric_id.is_empty()
        && numeric_id.chars().all(|c| c.is_ascii_digit())
    {
        if let Some(res) = fetch_netease_lyric_by_id(&client, numeric_id).await {
            return Some(res);
        }
    }

    // 2. LRCLIB synced lyrics search
    if let Some(res) = fetch_lrclib(&client, name, singer).await {
        return Some(res);
    }

    // 3. Netease search -> lyric fallback (especially helpful for kw/kg/mg/tx Chinese tracks)
    if let Some(ne_id) = search_netease_song_id(&client, name, singer).await {
        if let Some(res) = fetch_netease_lyric_by_id(&client, &ne_id).await {
            return Some(res);
        }
    }

    None
}

async fn fetch_netease_lyric_by_id(client: &Client, song_id: &str) -> Option<LyricResult> {
    let url = format!(
        "https://music.163.com/api/song/lyric?id={song_id}&lv=1&kv=1&tv=-1"
    );
    let resp = client
        .get(&url)
        .header("Referer", "https://music.163.com/")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let json: Value = resp.json().await.ok()?;
    let lyric = json
        .get("lrc")
        .and_then(|v| v.get("lyric"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())?;
    let tlyric = json
        .get("tlyric")
        .and_then(|v| v.get("lyric"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .unwrap_or_default();

    Some(LyricResult {
        lyric,
        tlyric,
        lyric_source: "网易云歌词".into(),
    })
}

async fn search_netease_song_id(client: &Client, name: &str, singer: &str) -> Option<String> {
    let clean_name = strip_brackets(name);
    let query = if singer.trim().is_empty() {
        clean_name
    } else {
        format!("{clean_name} {}", singer.trim())
    };
    let resp = client
        .get("https://music.163.com/api/search/get/web")
        .header("Referer", "https://music.163.com/")
        .query(&[
            ("s", query.as_str()),
            ("type", "1"),
            ("offset", "0"),
            ("limit", "3"),
        ])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let json: Value = resp.json().await.ok()?;
    let id = json
        .get("result")
        .and_then(|r| r.get("songs"))
        .and_then(|s| s.as_array())
        .and_then(|arr| arr.first())
        .and_then(|song| song.get("id"))
        .and_then(|v| v.as_i64())?;
    Some(id.to_string())
}

async fn fetch_lrclib(client: &Client, name: &str, singer: &str) -> Option<LyricResult> {
    let clean_name = strip_brackets(name);
    let mut query: Vec<(&str, String)> = vec![("track_name", clean_name)];
    if !singer.trim().is_empty() {
        query.push(("artist_name", singer.trim().to_string()));
    }

    let resp = client
        .get("https://lrclib.net/api/search")
        .query(&query)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let items: Vec<Value> = resp.json().await.ok()?;

    // Prefer syncedLyrics over plainLyrics
    for item in &items {
        if let Some(synced) = item
            .get("syncedLyrics")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            return Some(LyricResult {
                lyric: synced,
                tlyric: String::new(),
                lyric_source: "LRCLIB".into(),
            });
        }
    }
    for item in &items {
        if let Some(plain) = item
            .get("plainLyrics")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        {
            return Some(LyricResult {
                lyric: plain,
                tlyric: String::new(),
                lyric_source: "LRCLIB (纯文本)".into(),
            });
        }
    }
    None
}

fn find_non_empty_str(val: &Value, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(s) = val.get(*k).and_then(|v| v.as_str()) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn strip_brackets(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    for ch in s.chars() {
        match ch {
            '(' | '（' | '[' | '【' => depth += 1,
            ')' | '）' | ']' | '】' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        s.trim().to_string()
    } else {
        trimmed.to_string()
    }
}
