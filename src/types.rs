//! 糖粒 (Tangmote) API 类型定义
//!
//! 定义所有 API 请求和响应的数据结构。

use serde::{Deserialize, Serialize};

// ============================================================================
// 通用结构
// ============================================================================

/// API 统一响应包装
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    pub timestamp: i64,
    pub request_id: String,
}

/// API 错误响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorDetail {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ApiErrorBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

// ============================================================================
// 消息
// ============================================================================

/// 对话消息角色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Role::System => write!(f, "system"),
            Role::User => write!(f, "user"),
            Role::Assistant => write!(f, "assistant"),
        }
    }
}

/// 单条对话消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

impl Message {
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
        }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self::new(Role::System, content)
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self::new(Role::User, content)
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self::new(Role::Assistant, content)
    }
}

// ============================================================================
// 话题偏离检测
// ============================================================================

/// 检测请求
#[derive(Debug, Clone, Serialize)]
pub struct DetectRequest {
    pub messages: Vec<Message>,
    pub model: String,
}

impl DetectRequest {
    pub fn new(messages: Vec<Message>, model: impl Into<String>) -> Self {
        Self {
            messages,
            model: model.into(),
        }
    }
}

/// 检测响应数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectData {
    pub detect_token: String,
    pub is_deviation: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub msg: Option<String>,
}

/// 检测完整响应
pub type DetectResponse = ApiResponse<DetectData>;

// ============================================================================
// 对话补全
// ============================================================================

/// 对话补全请求
#[derive(Debug, Clone, Serialize)]
pub struct ChatCompletionRequest {
    pub messages: Vec<Message>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub detect_token: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

impl ChatCompletionRequest {
    /// 创建最简请求（仅消息，需后续设置 detect_token）
    pub fn new(messages: Vec<Message>) -> Self {
        Self {
            messages,
            code: None,
            detect_token: None,
            stream: None,
            model: None,
            temperature: None,
            max_tokens: None,
            top_p: None,
            reasoning_effort: None,
            session_id: None,
        }
    }

    /// 设置 detect_token
    pub fn with_detect_token(mut self, token: &str) -> Self {
        self.detect_token = Some(token.to_string());
        self
    }

    /// 设置 model
    pub fn with_model(mut self, model: Option<&str>) -> Self {
        self.model = model.map(|s| s.to_string());
        self
    }
}

/// 对话补全选择项中的消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChoiceMessage {
    pub role: String,
    pub content: String,
}

/// 单个补全选择
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoice {
    pub index: i32,
    pub message: ChoiceMessage,
    pub finish_reason: String,
}

/// 对话补全响应数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCompletionData {
    pub id: String,
    pub object: String,
    pub created: i64,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    pub choices: Vec<ChatChoice>,
}

/// 非流式对话完整响应
pub type ChatCompletionResponse = ApiResponse<ChatCompletionData>;

// ============================================================================
// SSE 流式增量
// ============================================================================

/// SSE 流式增量选择
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamDelta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// SSE 流式选择项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamChoice {
    pub index: i32,
    pub delta: StreamDelta,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
}

/// SSE 流式响应块
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamChunk {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub created: i64,
    #[serde(default)]
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default)]
    pub choices: Vec<StreamChoice>,
    /// 事件类型: "chat.completion.chunk" 或 "session"
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub event_type: Option<String>,
}

impl StreamChunk {
    /// 是否为会话事件（非内容块），应跳过
    pub fn is_session_event(&self) -> bool {
        self.event_type.as_deref() == Some("session")
    }
}

// ============================================================================
// 模型常量
// ============================================================================

/// 推荐模型名称常量
pub mod models {
    /// Tangmote 默认模型
    pub const TANGMOTE: &str = "tangmote-4.5.5";
    /// DeepSeek Chat
    pub const DEEPSEEK_CHAT: &str = "deepseek-chat";
    /// DeepSeek Reasoner
    pub const DEEPSEEK_REASONER: &str = "deepseek-reasoner";
}