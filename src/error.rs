//! 糖粒 (Tangmote) SDK 错误类型
//!
//! 统一错误处理，涵盖 HTTP、API 业务、序列化等各类错误。

use crate::types::ApiErrorDetail;
use thiserror::Error;

/// SDK 错误类型
#[derive(Error, Debug)]
pub enum TangmoteError {
    /// HTTP 请求错误
    #[error("HTTP 请求失败: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON 序列化/反序列化错误
    #[error("JSON 解析失败: {0}")]
    Json(#[from] serde_json::Error),

    /// URL 解析错误
    #[error("URL 解析失败: {0}")]
    Url(#[from] url::ParseError),

    /// API 返回业务错误（success=false）
    #[error("API 错误 [{code}]: {message}")]
    Api {
        code: i32,
        message: String,
        detail: Option<String>,
        request_id: String,
    },

    /// 认证失败 (401)
    #[error("认证失败: APIKEY 无效或已过期")]
    Unauthorized,

    /// 资源不足 (403)
    #[error("资源不足: 糖粒耗尽或令牌无效")]
    Forbidden,

    /// 参数错误 (400)
    #[error("请求参数错误: {0}")]
    BadRequest(String),

    /// 服务器内部错误 (500)
    #[error("服务器内部错误，请联系技术支持")]
    ServerError,

    /// 流式解析错误
    #[error("SSE 流解析错误: {0}")]
    StreamParse(String),

    /// APIKEY 未设置
    #[error("APIKEY 未设置，请调用 client.set_api_key() 或设置环境变量 TANGMOTE_API_KEY")]
    ApiKeyNotSet,

    /// 响应解析失败
    #[error("响应解析失败: {0}")]
    ResponseParse(String),

    /// 配置错误
    #[error("配置错误: {0}")]
    Config(String),
}

impl TangmoteError {
    /// 从 API 错误响应创建错误
    pub fn from_api_response(code: i32, message: String, error: Option<ApiErrorDetail>, request_id: String) -> Self {
        let detail = error.and_then(|e| e.detail.or_else(|| e.error.and_then(|b| b.detail)));

        match code {
            400 => TangmoteError::BadRequest(detail.unwrap_or_else(|| message.clone())),
            401 => TangmoteError::Unauthorized,
            403 => TangmoteError::Forbidden,
            500 => TangmoteError::ServerError,
            _ => TangmoteError::Api {
                code,
                message,
                detail,
                request_id,
            },
        }
    }
}