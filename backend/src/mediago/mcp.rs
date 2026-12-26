use std::time::Duration;

use reqwest::Client;
use serde_json::{json, Value};

use crate::config::MediaGoConfig;
use crate::error::{AppError, AppResult};

/// JSON-RPC 2.0 client for MediaGo's MCP endpoint (`POST /api/mcp`).
#[derive(Clone)]
pub struct MediaGoMcpClient {
    http: Client,
}

impl MediaGoMcpClient {
    pub fn new() -> AppResult<Self> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| AppError::Internal(format!("MCP HTTP 客户端初始化失败: {e}")))?;
        Ok(Self { http })
    }

    pub async fn ping(&self, cfg: &MediaGoConfig) -> AppResult<Value> {
        self.rpc_call(cfg, "ping", json!({})).await
    }

    pub async fn list_tools(&self, cfg: &MediaGoConfig) -> AppResult<Value> {
        self.rpc_call(cfg, "tools/list", json!({})).await
    }

    pub async fn call_tool(
        &self,
        cfg: &MediaGoConfig,
        tool_name: &str,
        arguments: Value,
    ) -> AppResult<Value> {
        let result = self
            .rpc_call(
                cfg,
                "tools/call",
                json!({
                    "name": tool_name,
                    "arguments": arguments,
                }),
            )
            .await?;

        // MediaGo serializes tool JSON inside result.content[0].text
        if let Some(text) = result
            .get("content")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|item| item.get("text"))
            .and_then(|t| t.as_str())
        {
            if let Ok(parsed) = serde_json::from_str::<Value>(text) {
                return Ok(parsed);
            }
            return Ok(json!({ "text": text }));
        }

        Ok(result)
    }

    async fn rpc_call(&self, cfg: &MediaGoConfig, method: &str, params: Value) -> AppResult<Value> {
        if !cfg.is_configured() {
            return Err(AppError::NotConfigured);
        }
        if cfg.mcp_token.trim().is_empty() {
            return Err(AppError::BadRequest(
                "未配置 MCP Token，无法调用 MediaGo MCP 接口".into(),
            ));
        }

        let base_url = cfg.normalized_base_url()?;
        let url = format!("{base_url}/api/mcp");

        let resp = self
            .http
            .post(&url)
            .header("Authorization", format!("Bearer {}", cfg.mcp_token.trim()))
            .header("X-MCP-Token", cfg.mcp_token.trim())
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": method,
                "params": params,
            }))
            .send()
            .await
            .map_err(|e| AppError::Upstream(format!("MCP 请求失败: {e}")))?;

        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .map_err(|e| AppError::Upstream(format!("MCP 响应解析失败: {e}")))?;

        if !status.is_success() {
            return Err(AppError::Upstream(format!(
                "MCP 返回 HTTP {status}: {}",
                body
            )));
        }

        if let Some(err) = body.get("error") {
            return Err(AppError::Upstream(format!("MCP JSON-RPC 错误: {err}")));
        }

        Ok(body.get("result").cloned().unwrap_or(body))
    }
}
