use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{AppError, AppResult};

/// Persisted MediaGo & player runtime configuration stored in SQLite.
/// Never hardcoded; user configures this on first run or via Settings.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaGoConfig {
    pub base_url: String,
    pub username: String,
    pub password: String,
    pub mcp_token: String,
    pub default_quality: String,
    pub auto_cache_metadata: bool,
}

impl MediaGoConfig {
    pub fn is_configured(&self) -> bool {
        !self.base_url.trim().is_empty()
    }

    pub fn normalized_base_url(&self) -> AppResult<String> {
        normalize_base_url(&self.base_url)
    }

    pub fn to_public_view(&self) -> PublicMediaGoConfig {
        PublicMediaGoConfig {
            configured: self.is_configured(),
            base_url: self.base_url.clone(),
            username: self.username.clone(),
            has_password: !self.password.is_empty(),
            has_mcp_token: !self.mcp_token.is_empty(),
            default_quality: if self.default_quality.is_empty() {
                "320k".to_string()
            } else {
                self.default_quality.clone()
            },
            auto_cache_metadata: self.auto_cache_metadata,
        }
    }
}

/// Safe view returned to frontend (never exposes raw password or MCP token).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicMediaGoConfig {
    pub configured: bool,
    pub base_url: String,
    pub username: String,
    pub has_password: bool,
    pub has_mcp_token: bool,
    pub default_quality: String,
    pub auto_cache_metadata: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateMediaGoConfigRequest {
    pub base_url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub clear_password: bool,
    #[serde(default)]
    pub mcp_token: Option<String>,
    #[serde(default)]
    pub clear_mcp_token: bool,
    #[serde(default)]
    pub default_quality: Option<String>,
    #[serde(default)]
    pub auto_cache_metadata: Option<bool>,
}

pub fn normalize_base_url(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::BadRequest("MediaGo 服务地址不能为空".into()));
    }

    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };

    let parsed = Url::parse(&with_scheme)
        .map_err(|e| AppError::BadRequest(format!("无效的服务地址: {e}")))?;

    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(AppError::BadRequest("服务地址仅支持 http:// 或 https://".into()));
    }
    if parsed.host_str().is_none() {
        return Err(AppError::BadRequest("服务地址缺少主机名或 IP".into()));
    }

    Ok(parsed.as_str().trim_end_matches('/').to_string())
}
