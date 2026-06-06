//! 糖粒 (Tangmote) HTTP 客户端核心
//!
//! 提供异步 HTTP 客户端，封装认证、请求发送、响应解析等能力。
//! 支持自定义 Base URL、超时、连接池等配置。

use crate::error::TangmoteError;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::de::DeserializeOwned;
use std::env;
use std::sync::Arc;
use std::time::Duration;

/// 默认 API Base URL
pub const DEFAULT_BASE_URL: &str = "https://apix.tangmote.com";

/// 糖粒 API 客户端
///
/// # 示例
///
/// ```no_run
/// use tangmote_sdk::TangmoteClient;
///
/// let client = TangmoteClient::new("your-api-key-here").unwrap();
/// ```
#[derive(Clone)]
pub struct TangmoteClient {
    pub(crate) http: reqwest::Client,
    pub(crate) base_url: Arc<String>,
    pub(crate) api_key: Arc<String>,
}

impl std::fmt::Debug for TangmoteClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TangmoteClient")
            .field("base_url", &self.base_url)
            .field("api_key", &"***")
            .finish()
    }
}

impl TangmoteClient {
    /// 使用给定的 API Key 创建客户端
    ///
    /// 使用默认 Base URL (`https://apix.tangmote.com`)
    pub fn new(api_key: impl Into<String>) -> Result<Self, TangmoteError> {
        Self::builder().api_key(api_key).build()
    }

    /// 从环境变量 `TANGMOTE_API_KEY` 读取 API Key 创建客户端
    ///
    /// 可选通过 `TANGMOTE_BASE_URL` 自定义 Base URL
    pub fn from_env() -> Result<Self, TangmoteError> {
        let api_key = env::var("TANGMOTE_API_KEY")
            .map_err(|_| TangmoteError::ApiKeyNotSet)?;
        Self::builder().api_key(api_key).build()
    }

    /// 创建 Builder
    pub fn builder() -> TangmoteClientBuilder {
        TangmoteClientBuilder::default()
    }

    /// 构建请求 URL 路径
    pub(crate) fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    /// 发送 POST JSON 请求并解析响应
    pub(crate) async fn post_json<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl serde::Serialize,
    ) -> Result<T, TangmoteError> {
        let url = self.url(path);

        let resp = self
            .http
            .post(&url)
            .headers(self.default_headers()?)
            .json(body)
            .send()
            .await?;

        let status = resp.status();
        let text = resp.text().await?;

        if !status.is_success() {
            return Err(TangmoteError::ResponseParse(format!(
                "HTTP {}: {}",
                status.as_u16(),
                &text[..text.len().min(500)]
            )));
        }

        serde_json::from_str(&text).map_err(TangmoteError::from)
    }

    /// 发送 POST 请求，返回原始 reqwest::Response（用于流式处理）
    pub(crate) async fn post_stream(
        &self,
        path: &str,
        body: &impl serde::Serialize,
    ) -> Result<reqwest::Response, TangmoteError> {
        let url = self.url(path);

        let resp = self
            .http
            .post(&url)
            .headers(self.default_headers()?)
            .json(body)
            .send()
            .await?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await?;
            return Err(TangmoteError::ResponseParse(format!(
                "HTTP {}: {}",
                status.as_u16(),
                &text[..text.len().min(500)]
            )));
        }

        Ok(resp)
    }

    /// 构建默认请求头
    fn default_headers(&self) -> Result<HeaderMap, TangmoteError> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.api_key))
                .map_err(|e| TangmoteError::Config(format!("无效的 API Key: {}", e)))?,
        );
        Ok(headers)
    }
}

/// TangmoteClient 构建器
#[derive(Debug)]
pub struct TangmoteClientBuilder {
    api_key: Option<String>,
    base_url: String,
    timeout_secs: u64,
    connect_timeout_secs: u64,
    pool_max_idle: usize,
}

impl Default for TangmoteClientBuilder {
    fn default() -> Self {
        let base_url = env::var("TANGMOTE_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string());
        Self {
            api_key: None,
            base_url,
            timeout_secs: 120,
            connect_timeout_secs: 10,
            pool_max_idle: 5,
        }
    }
}

impl TangmoteClientBuilder {
    /// 设置 API Key（必填）
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// 设置 Base URL（默认 `https://apix.tangmote.com`）
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// 请求超时（秒），默认 120
    pub fn timeout(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    /// 连接超时（秒），默认 10
    pub fn connect_timeout(mut self, secs: u64) -> Self {
        self.connect_timeout_secs = secs;
        self
    }

    /// 连接池最大空闲连接数
    pub fn pool_max_idle(mut self, max: usize) -> Self {
        self.pool_max_idle = max;
        self
    }

    /// 构建客户端
    pub fn build(self) -> Result<TangmoteClient, TangmoteError> {
        let api_key = self
            .api_key
            .ok_or(TangmoteError::ApiKeyNotSet)?;

        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(self.timeout_secs))
            .connect_timeout(Duration::from_secs(self.connect_timeout_secs))
            .pool_max_idle_per_host(self.pool_max_idle)
            .user_agent(format!("tangmote-rust-sdk/{}", env!("CARGO_PKG_VERSION")))
            .build()?;

        Ok(TangmoteClient {
            http,
            base_url: Arc::new(self.base_url),
            api_key: Arc::new(api_key),
        })
    }
}