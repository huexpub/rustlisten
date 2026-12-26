use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::config::MediaGoConfig;
use crate::error::{AppError, AppResult};

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotSummary {
    pub cache_key: String,
    pub kind: String,
    pub title: String,
    pub cover_url: String,
    pub source: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackBinding {
    pub track_key: String,
    pub title: String,
    pub artist: String,
    pub bound_source: String,
    pub bound_songmid: String,
    pub bound_id: String,
    pub bound_name: String,
    pub bound_singer: String,
    pub bound_album: String,
    pub duration_sec: Option<i64>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPlaylist {
    pub id: String,
    pub title: String,
    pub cover_url: String,
    pub description: String,
    pub track_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: i64,
    pub track_key: String,
    pub track: Value,
    pub played_at: String,
}

impl Database {
    pub fn open<P: AsRef<Path>>(path: P) -> AppResult<Self> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| AppError::Internal(format!("无法创建数据目录: {e}")))?;
            }
        }

        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS app_config (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS cached_snapshots (
                cache_key TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                cover_url TEXT NOT NULL DEFAULT '',
                source TEXT NOT NULL DEFAULT '',
                payload_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS track_bindings (
                track_key TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                artist TEXT NOT NULL,
                bound_source TEXT NOT NULL,
                bound_songmid TEXT NOT NULL,
                bound_id TEXT NOT NULL,
                bound_name TEXT NOT NULL,
                bound_singer TEXT NOT NULL,
                bound_album TEXT NOT NULL DEFAULT '',
                duration_sec INTEGER,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS user_playlists (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                cover_url TEXT NOT NULL DEFAULT '',
                description TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS user_playlist_tracks (
                playlist_id TEXT NOT NULL,
                track_key TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,
                track_json TEXT NOT NULL,
                added_at TEXT NOT NULL,
                PRIMARY KEY (playlist_id, track_key),
                FOREIGN KEY (playlist_id) REFERENCES user_playlists(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS play_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                track_key TEXT NOT NULL,
                track_json TEXT NOT NULL,
                played_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_play_history_played_at ON play_history(played_at DESC);
            ",
        )?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };

        // Ensure default "我喜欢的音乐" playlist exists
        db.ensure_favorites_playlist()?;
        Ok(db)
    }

    fn lock(&self) -> AppResult<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| AppError::Internal("数据库锁异常".into()))
    }

    fn ensure_favorites_playlist(&self) -> AppResult<()> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT OR IGNORE INTO user_playlists (id, title, cover_url, description, created_at, updated_at)
             VALUES ('favorites', '我喜欢的音乐', '', '默认收藏歌单', ?1, ?1)",
            params![now],
        )?;
        Ok(())
    }

    // ---- Config ----

    pub fn load_config(&self) -> AppResult<MediaGoConfig> {
        let conn = self.lock()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value FROM app_config WHERE key = 'mediago_config'",
                [],
                |row| row.get(0),
            )
            .optional()?;

        match raw {
            Some(s) => serde_json::from_str(&s)
                .map_err(|e| AppError::Internal(format!("配置解析失败: {e}"))),
            None => Ok(MediaGoConfig {
                default_quality: "320k".into(),
                auto_cache_metadata: true,
                ..Default::default()
            }),
        }
    }

    pub fn save_config(&self, cfg: &MediaGoConfig) -> AppResult<()> {
        let conn = self.lock()?;
        let json = serde_json::to_string(cfg)
            .map_err(|e| AppError::Internal(format!("配置序列化失败: {e}")))?;
        conn.execute(
            "INSERT INTO app_config (key, value) VALUES ('mediago_config', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json],
        )?;
        Ok(())
    }

    // ---- Metadata Snapshots ----

    pub fn save_snapshot(
        &self,
        cache_key: &str,
        kind: &str,
        title: &str,
        cover_url: &str,
        source: &str,
        payload: &Value,
    ) -> AppResult<()> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        let payload_json = serde_json::to_string(payload)
            .map_err(|e| AppError::Internal(format!("快照序列化失败: {e}")))?;
        conn.execute(
            "INSERT INTO cached_snapshots (cache_key, kind, title, cover_url, source, payload_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(cache_key) DO UPDATE SET
               title = excluded.title,
               cover_url = excluded.cover_url,
               source = excluded.source,
               payload_json = excluded.payload_json,
               updated_at = excluded.updated_at",
            params![cache_key, kind, title, cover_url, source, payload_json, now],
        )?;
        Ok(())
    }

    pub fn get_snapshot(&self, cache_key: &str) -> AppResult<Option<(Value, String)>> {
        let conn = self.lock()?;
        let row: Option<(String, String)> = conn
            .query_row(
                "SELECT payload_json, updated_at FROM cached_snapshots WHERE cache_key = ?1",
                params![cache_key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;

        match row {
            Some((json_str, updated_at)) => {
                let val: Value = serde_json::from_str(&json_str)
                    .map_err(|e| AppError::Internal(format!("快照反序列化失败: {e}")))?;
                Ok(Some((val, updated_at)))
            }
            None => Ok(None),
        }
    }

    pub fn list_snapshots(&self, kind: Option<&str>) -> AppResult<Vec<SnapshotSummary>> {
        let conn = self.lock()?;
        let mut results = Vec::new();
        if let Some(k) = kind {
            let mut stmt = conn.prepare(
                "SELECT cache_key, kind, title, cover_url, source, updated_at
                 FROM cached_snapshots WHERE kind = ?1 ORDER BY updated_at DESC LIMIT 200",
            )?;
            let rows = stmt.query_map(params![k], |r| {
                Ok(SnapshotSummary {
                    cache_key: r.get(0)?,
                    kind: r.get(1)?,
                    title: r.get(2)?,
                    cover_url: r.get(3)?,
                    source: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for row in rows {
                results.push(row?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT cache_key, kind, title, cover_url, source, updated_at
                 FROM cached_snapshots ORDER BY updated_at DESC LIMIT 200",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(SnapshotSummary {
                    cache_key: r.get(0)?,
                    kind: r.get(1)?,
                    title: r.get(2)?,
                    cover_url: r.get(3)?,
                    source: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for row in rows {
                results.push(row?);
            }
        }
        Ok(results)
    }

    pub fn delete_snapshot(&self, cache_key: &str) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM cached_snapshots WHERE cache_key = ?1",
            params![cache_key],
        )?;
        Ok(())
    }

    // ---- Track Bindings ----

    pub fn get_track_binding(&self, track_key: &str) -> AppResult<Option<TrackBinding>> {
        let conn = self.lock()?;
        let item = conn
            .query_row(
                "SELECT track_key, title, artist, bound_source, bound_songmid, bound_id,
                        bound_name, bound_singer, bound_album, duration_sec, updated_at
                 FROM track_bindings WHERE track_key = ?1",
                params![track_key],
                |r| {
                    Ok(TrackBinding {
                        track_key: r.get(0)?,
                        title: r.get(1)?,
                        artist: r.get(2)?,
                        bound_source: r.get(3)?,
                        bound_songmid: r.get(4)?,
                        bound_id: r.get(5)?,
                        bound_name: r.get(6)?,
                        bound_singer: r.get(7)?,
                        bound_album: r.get(8)?,
                        duration_sec: r.get(9)?,
                        updated_at: r.get(10)?,
                    })
                },
            )
            .optional()?;
        Ok(item)
    }

    pub fn save_track_binding(&self, binding: &TrackBinding) -> AppResult<()> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO track_bindings
             (track_key, title, artist, bound_source, bound_songmid, bound_id,
              bound_name, bound_singer, bound_album, duration_sec, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(track_key) DO UPDATE SET
               bound_source = excluded.bound_source,
               bound_songmid = excluded.bound_songmid,
               bound_id = excluded.bound_id,
               bound_name = excluded.bound_name,
               bound_singer = excluded.bound_singer,
               bound_album = excluded.bound_album,
               duration_sec = excluded.duration_sec,
               updated_at = excluded.updated_at",
            params![
                binding.track_key,
                binding.title,
                binding.artist,
                binding.bound_source,
                binding.bound_songmid,
                binding.bound_id,
                binding.bound_name,
                binding.bound_singer,
                binding.bound_album,
                binding.duration_sec,
                now,
            ],
        )?;
        Ok(())
    }

    // ---- User Playlists ----

    pub fn list_user_playlists(&self) -> AppResult<Vec<UserPlaylist>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT p.id, p.title, p.cover_url, p.description, p.created_at, p.updated_at,
                    (SELECT COUNT(*) FROM user_playlist_tracks t WHERE t.playlist_id = p.id) AS cnt
             FROM user_playlists p
             ORDER BY CASE WHEN p.id = 'favorites' THEN 0 ELSE 1 END, p.updated_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(UserPlaylist {
                id: r.get(0)?,
                title: r.get(1)?,
                cover_url: r.get(2)?,
                description: r.get(3)?,
                created_at: r.get(4)?,
                updated_at: r.get(5)?,
                track_count: r.get(6)?,
            })
        })?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    pub fn create_user_playlist(
        &self,
        title: &str,
        cover_url: &str,
        description: &str,
    ) -> AppResult<UserPlaylist> {
        let conn = self.lock()?;
        let id = format!("pl_{}", Uuid::new_v4().simple());
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO user_playlists (id, title, cover_url, description, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![id, title, cover_url, description, now],
        )?;
        Ok(UserPlaylist {
            id,
            title: title.to_string(),
            cover_url: cover_url.to_string(),
            description: description.to_string(),
            track_count: 0,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn delete_user_playlist(&self, id: &str) -> AppResult<()> {
        if id == "favorites" {
            return Err(AppError::BadRequest("默认收藏歌单不可删除".into()));
        }
        let conn = self.lock()?;
        conn.execute("DELETE FROM user_playlists WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_user_playlist_tracks(&self, playlist_id: &str) -> AppResult<Vec<Value>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT track_json FROM user_playlist_tracks
             WHERE playlist_id = ?1 ORDER BY position ASC, added_at DESC",
        )?;
        let rows = stmt.query_map(params![playlist_id], |r| r.get::<_, String>(0))?;
        let mut tracks = Vec::new();
        for row in rows {
            let s = row?;
            if let Ok(v) = serde_json::from_str::<Value>(&s) {
                tracks.push(v);
            }
        }
        Ok(tracks)
    }

    pub fn add_track_to_playlist(
        &self,
        playlist_id: &str,
        track_key: &str,
        track: &Value,
    ) -> AppResult<()> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        let track_json = serde_json::to_string(track)
            .map_err(|e| AppError::Internal(format!("曲目序列化失败: {e}")))?;
        let max_pos: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position), -1) FROM user_playlist_tracks WHERE playlist_id = ?1",
                params![playlist_id],
                |r| r.get(0),
            )
            .unwrap_or(-1);

        conn.execute(
            "INSERT INTO user_playlist_tracks (playlist_id, track_key, position, track_json, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(playlist_id, track_key) DO UPDATE SET
               track_json = excluded.track_json,
               added_at = excluded.added_at",
            params![playlist_id, track_key, max_pos + 1, track_json, now],
        )?;
        conn.execute(
            "UPDATE user_playlists SET updated_at = ?2 WHERE id = ?1",
            params![playlist_id, now],
        )?;
        Ok(())
    }

    pub fn remove_track_from_playlist(&self, playlist_id: &str, track_key: &str) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM user_playlist_tracks WHERE playlist_id = ?1 AND track_key = ?2",
            params![playlist_id, track_key],
        )?;
        Ok(())
    }

    // ---- Play History ----

    pub fn record_history(&self, track_key: &str, track: &Value) -> AppResult<()> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        let track_json = serde_json::to_string(track)
            .map_err(|e| AppError::Internal(format!("历史序列化失败: {e}")))?;
        // Remove previous duplicate of same track_key to keep history clean
        conn.execute(
            "DELETE FROM play_history WHERE track_key = ?1",
            params![track_key],
        )?;
        conn.execute(
            "INSERT INTO play_history (track_key, track_json, played_at) VALUES (?1, ?2, ?3)",
            params![track_key, track_json, now],
        )?;
        // Cap at 500 items
        conn.execute(
            "DELETE FROM play_history WHERE id NOT IN (SELECT id FROM play_history ORDER BY id DESC LIMIT 500)",
            [],
        )?;
        Ok(())
    }

    pub fn list_history(&self, limit: i64) -> AppResult<Vec<HistoryItem>> {
        let conn = self.lock()?;
        let capped = limit.clamp(1, 200);
        let mut stmt = conn.prepare(
            "SELECT id, track_key, track_json, played_at FROM play_history ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![capped], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        let mut items = Vec::new();
        for row in rows {
            let (id, track_key, track_json, played_at) = row?;
            if let Ok(track) = serde_json::from_str::<Value>(&track_json) {
                items.push(HistoryItem {
                    id,
                    track_key,
                    track,
                    played_at,
                });
            }
        }
        Ok(items)
    }
}
