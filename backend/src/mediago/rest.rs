use std::sync::Arc;
use std::time::Duration;

use reqwest::cookie::Jar;
use reqwest::header::{HeaderMap, HeaderValue, COOKIE, ORIGIN, REFERER, SET_COOKIE};
use reqwest::{Client, Method, Response, StatusCode};
use serde_json::{json, Value};
use tokio::sync::RwLock;

use crate::config::MediaGoConfig;
use crate::error::{AppError, AppResult};

/// Stateful HTTP client for MediaGo's REST API (/api/music/*, /api/access/login).
/// Automatically manages HttpOnly session cookies (`mediago_access`) and same-origin headers.
#[derive(Clone)]
pub struct MediaGoRestClient {
    inner: Arc<RwLock<ClientState>>,
}

struct ClientState {
    config: MediaGoConfig,
    _jar: Arc<Jar>,
    http: Client,
    logged_in: bool,
    /// Explicit `Cookie` header extracted from `Set-Cookie` on login so it works
    /// reliably even over plain HTTP LAN IPs when upstream sets `Secure`.
    cookie_header: Option<String>,
}

impl MediaGoRestClient {
    pub fn new(config: MediaGoConfig) -> AppResult<Self> {
        let state = build_state(config)?;
        Ok(Self {
            inner: Arc::new(RwLock::new(state)),
        })
    }

    pub async fn reload(&self, config: MediaGoConfig) -> AppResult<()> {
        let new_state = build_state(config)?;
        let mut guard = self.inner.write().await;
        *guard = new_state;
        Ok(())
    }

    pub async fn get_config(&self) -> MediaGoConfig {
        self.inner.read().await.config.clone()
    }

    async fn require_base_url(
        &self,
    ) -> AppResult<(String, Client, MediaGoConfig, bool, Option<String>)> {
        let guard = self.inner.read().await;
        if !guard.config.is_configured() {
            return Err(AppError::NotConfigured);
        }
        let base_url = guard.config.normalized_base_url()?;
        Ok((
            base_url,
            guard.http.clone(),
            guard.config.clone(),
            guard.logged_in,
            guard.cookie_header.clone(),
        ))
    }

    /// Perform MediaGo login (`POST /api/access/login`) if password or username is configured.
    pub async fn ensure_login(&self, force: bool) -> AppResult<Value> {
        let (base_url, http, cfg, logged_in, existing_cookie) = self.require_base_url().await?;
        if logged_in && !force {
            return Ok(json!({ "authenticated": true }));
        }

        let login_url = format!("{base_url}/api/access/login");

        // When not forced, probe current session status first
        if !force {
            let mut probe_req = http.get(&login_url);
            if let Some(cookie) = &existing_cookie {
                probe_req = probe_req.header(COOKIE, cookie);
            }
            let resp = probe_req
                .send()
                .await
                .map_err(|e| AppError::Upstream(format!("无法连接到 MediaGo ({base_url}): {e}")))?;

            let status_code = resp.status();
            let status_json: Value = resp.json().await.unwrap_or_else(|_| json!({}));

            if status_code.is_success() {
                let already_auth = status_json
                    .get("authenticated")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                // Only treat as no-auth-needed if MediaGo explicitly reports `password_required: false`
                // AND the user did not supply a password.
                let explicitly_no_password = status_json
                    .get("password_required")
                    .and_then(|v| v.as_bool())
                    == Some(false);

                if already_auth || (explicitly_no_password && cfg.password.is_empty()) {
                    let mut guard = self.inner.write().await;
                    guard.logged_in = true;
                    return Ok(status_json);
                }
            }
        }

        if cfg.password.is_empty() && cfg.username.is_empty() {
            return Err(AppError::UpstreamAuth(
                "MediaGo 开启了登录验证，但当前未填写用户名或密码".into(),
            ));
        }

        // POST /api/access/login with same-origin headers
        let mut headers = HeaderMap::new();
        if let Ok(origin_val) = HeaderValue::from_str(&base_url) {
            headers.insert(ORIGIN, origin_val.clone());
            headers.insert(REFERER, origin_val);
        }

        let payload = if cfg.username.trim().is_empty() {
            json!({ "password": cfg.password })
        } else {
            json!({
                "username": cfg.username.trim(),
                "password": cfg.password,
            })
        };

        let login_resp = http
            .post(&login_url)
            .headers(headers)
            .json(&payload)
            .send()
            .await
            .map_err(|e| AppError::Upstream(format!("登录 MediaGo 失败: {e}")))?;

        let code = login_resp.status();
        let extracted_cookie = extract_cookie_header(login_resp.headers());
        let body: Value = login_resp.json().await.unwrap_or_else(|_| json!({}));

        if !code.is_success() {
            let msg = body
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("用户名或密码错误");
            return Err(AppError::UpstreamAuth(format!("HTTP {code}: {msg}")));
        }

        // Some MediaGo builds may return 200 with { authenticated: false, error: "..." }
        if body.get("authenticated").and_then(|v| v.as_bool()) == Some(false) {
            let msg = body
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("登录未通过，请检查用户名与密码");
            return Err(AppError::UpstreamAuth(msg.to_string()));
        }

        let mut guard = self.inner.write().await;
        guard.logged_in = true;
        if extracted_cookie.is_some() {
            guard.cookie_header = extracted_cookie;
        }
        Ok(body)
    }

    /// Execute a JSON request against MediaGo REST API, auto-retrying once on 401.
    pub async fn request_json(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<Value>,
    ) -> AppResult<Value> {
        self.ensure_login(false).await?;
        let resp = self
            .send_raw(method.clone(), path, query, body.clone(), None)
            .await?;

        let resp = if resp.status() == StatusCode::UNAUTHORIZED {
            self.ensure_login(true).await?;
            self.send_raw(method, path, query, body, None).await?
        } else {
            resp
        };

        let status = resp.status();
        let text = resp
            .text()
            .await
            .map_err(|e| AppError::Upstream(format!("读取 MediaGo 响应失败: {e}")))?;

        if !status.is_success() {
            let err_msg = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(String::from))
                .unwrap_or_else(|| text.chars().take(300).collect());
            return Err(AppError::Upstream(format!(
                "MediaGo {path} 返回 HTTP {status}: {err_msg}"
            )));
        }

        if text.trim().is_empty() {
            return Ok(json!({ "ok": true }));
        }

        serde_json::from_str(&text)
            .map_err(|e| AppError::Upstream(format!("MediaGo {path} JSON 解析失败: {e}")))
    }

    /// Proxy a streaming audio response (with optional HTTP Range header).
    pub async fn stream_audio(
        &self,
        path: &str,
        query: &[(String, String)],
        range_header: Option<&str>,
    ) -> AppResult<Response> {
        self.ensure_login(false).await?;
        let resp = self
            .send_raw(Method::GET, path, query, None, range_header)
            .await?;

        let resp = if resp.status() == StatusCode::UNAUTHORIZED {
            self.ensure_login(true).await?;
            self.send_raw(Method::GET, path, query, None, range_header)
                .await?
        } else {
            resp
        };

        if !resp.status().is_success() && resp.status() != StatusCode::PARTIAL_CONTENT {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::Upstream(format!(
                "音频流代理失败 HTTP {status}: {}",
                text.chars().take(200).collect::<String>()
            )));
        }

        Ok(resp)
    }

    /// Stream an arbitrary direct audio URL (returned by `/api/music/url`) with Range support.
    pub async fn stream_direct_url(
        &self,
        direct_url: &str,
        range_header: Option<&str>,
    ) -> AppResult<Response> {
        let (_, http, _, _, _) = self.require_base_url().await?;
        let mut req = http.get(direct_url);
        if let Some(range) = range_header {
            req = req.header("Range", range);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| AppError::Upstream(format!("直链音频请求失败: {e}")))?;

        if !resp.status().is_success() && resp.status() != StatusCode::PARTIAL_CONTENT {
            return Err(AppError::Upstream(format!(
                "直链音频返回 HTTP {}",
                resp.status()
            )));
        }
        Ok(resp)
    }

    async fn send_raw(
        &self,
        method: Method,
        path: &str,
        query: &[(String, String)],
        body: Option<Value>,
        range_header: Option<&str>,
    ) -> AppResult<Response> {
        let (base_url, http, _, _, cookie_header) = self.require_base_url().await?;
        let full_url = format!("{base_url}{path}");

        let mut req = http.request(method.clone(), &full_url);
        if !query.is_empty() {
            req = req.query(query);
        }

        if let Some(cookie) = cookie_header {
            req = req.header(COOKIE, cookie);
        }

        // Attach Origin/Referer for write requests to satisfy MediaGo CSRF protection
        if method != Method::GET && method != Method::HEAD {
            req = req.header(ORIGIN, &base_url).header(REFERER, &base_url);
        }

        if let Some(range) = range_header {
            req = req.header("Range", range);
        }

        if let Some(b) = body {
            req = req.json(&b);
        }

        req.send()
            .await
            .map_err(|e| AppError::Upstream(format!("请求 MediaGo {path} 失败: {e}")))
    }

    /// Test connectivity and authenticated access against a candidate config without mutating saved state.
    pub async fn test_candidate(candidate: &MediaGoConfig) -> AppResult<Value> {
        let temp_client = Self::new(candidate.clone())?;
        let login_info = temp_client.ensure_login(true).await?;
        let has_cookie = temp_client.inner.read().await.cookie_header.is_some();

        // Verify an authenticated music endpoint actually succeeds (do not swallow 401!)
        let sources = temp_client
            .request_json(Method::GET, "/api/music/sources", &[], None)
            .await?;
        let version = temp_client
            .request_json(Method::GET, "/api/version", &[], None)
            .await
            .ok();

        Ok(json!({
            "rest_ok": true,
            "has_session_cookie": has_cookie,
            "login": login_info,
            "version": version,
            "music_sources_preview": sources,
        }))
    }
}

/// Extract `name=value` pairs from all `Set-Cookie` response headers and join with `; `.
fn extract_cookie_header(headers: &HeaderMap) -> Option<String> {
    let pairs: Vec<String> = headers
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|raw| raw.split(';').next())
        .map(|s| s.trim().to_string())
        .filter(|s| s.contains('='))
        .collect();

    if pairs.is_empty() {
        None
    } else {
        Some(pairs.join("; "))
    }
}

fn build_state(config: MediaGoConfig) -> AppResult<ClientState> {
    let jar = Arc::new(Jar::default());
    let http = Client::builder()
        .cookie_provider(jar.clone())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::Internal(format!("HTTP 客户端初始化失败: {e}")))?;

    Ok(ClientState {
        config,
        _jar: jar,
        http,
        logged_in: false,
        cookie_header: None,
    })
}
