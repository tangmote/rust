//! 糖粒 (Tangmote) 专业级 Rust SDK
//!
//! 糖粒 API 提供了一套完整的多轮对话接口，核心设计理念是 **"先检测，再对话"**。
//! 在每次 AI 对话之前，系统会先对用户消息进行话题偏离检测，然后将检测结果注入对话补全流程。
//!
//! # 快速开始
//!
//! 注意：糖粒 API 要求每次对话前必须先检测话题偏离，获取 `detect_token`。
//! 推荐使用便捷方法 `detect_and_complete()` 一键完成检测+对话。
//!
//! ```no_run
//! use tangmote_sdk::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = TangmoteClient::new("your-api-key-here")?;
//!
//!     // 推荐：一键检测 + 对话
//!     let messages = vec![Message::user("推荐几本 AI 相关的书")];
//!     let resp = client.detect_and_complete(messages, models::TANGMOTE).await?;
//!     println!("话题偏离: {}", resp.is_deviation);
//!     println!("AI: {}", resp.reply.unwrap().choices[0].message.content);
//!
//!     Ok(())
//! }
//! ```
//!
//! # 流式对话
//!
//! ```no_run
//! use tangmote_sdk::prelude::*;
//! use tokio_stream::StreamExt;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = TangmoteClient::new("your-api-key-here")?;
//!
//!     let messages = vec![Message::user("用 Rust 写一个 Hello World")];
//!     let mut stream = client.detect_and_stream(messages, models::TANGMOTE).await?;
//!     while let Some(chunk) = stream.next().await {
//!         match chunk {
//!             Ok(chunk) => {
//!                 for choice in &chunk.choices {
//!                     if let Some(ref content) = choice.delta.content {
//!                         print!("{}", content);
//!                     }
//!                 }
//!             }
//!             Err(e) => eprintln!("错误: {}", e),
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! # 使用预设场景模块
//!
//! ```no_run
//! use tangmote_sdk::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = TangmoteClient::new("your-api-key-here")?;
//!
//!     let messages = vec![Message::user("我心情很低落，怎么调节？")];
//!     let resp = client.detect_and_complete_with(
//!         messages, models::TANGMOTE,
//!         |b| b.code(modules::life_assistant::EMOTION_REGULATION),
//!     ).await?;
//!     println!("AI: {}", resp.reply.unwrap().choices[0].message.content);
//!
//!     Ok(())
//! }
//! ```

pub mod chat;
pub mod client;
pub mod detect;
pub mod error;
pub mod modules;
pub mod types;

// 类型重导出
pub use client::{TangmoteClient, TangmoteClientBuilder};
pub use error::TangmoteError;
pub use types::{
    ChatChoice, ChatCompletionData, ChatCompletionRequest, ChatCompletionResponse,
    DetectData, DetectRequest, DetectResponse, Message, Role, StreamChunk, StreamChoice,
    StreamDelta,
};
pub use chat::{Chat, ChatRequestBuilder, ChatStream};
pub use detect::Detect;

/// 常用类型与常量预导入
pub mod prelude {
    pub use crate::chat::{Chat, ChatRequestBuilder, ChatStream};
    pub use crate::client::{TangmoteClient, TangmoteClientBuilder};
    pub use crate::detect::Detect;
    pub use crate::error::TangmoteError;
    pub use crate::modules;
    pub use crate::types::{
        self,
        models,
        ChatChoice, ChatCompletionData, ChatCompletionRequest, ChatCompletionResponse,
        ChoiceMessage, DetectData, DetectRequest, DetectResponse, Message, Role, StreamChunk,
        StreamChoice, StreamDelta,
    };
}

// 便捷入口方法

/// 检测 + 对话的综合结果
#[derive(Debug, Clone)]
pub struct DetectAndChatResult {
    pub detect_token: String,
    pub is_deviation: bool,
    pub detect_msg: Option<String>,
    pub reply: Option<ChatCompletionData>,
}

impl TangmoteClient {
    /// 获取对话补全模块
    pub fn chat(&self) -> Chat<'_> {
        Chat::new(self)
    }

    /// 获取话题检测模块
    pub fn detect(&self) -> Detect<'_> {
        Detect::new(self)
    }

    /// 一键检测 + 非流式对话（推荐使用）
    ///
    /// 先调用 `/api/deviation/detect` 获取 detect_token，
    /// 再调用 `/api/chat/completions` 完成对话。
    pub async fn detect_and_complete(
        &self,
        messages: Vec<Message>,
        model: impl Into<String>,
    ) -> Result<DetectAndChatResult, TangmoteError> {
        let model = model.into();
        let detect = self.detect().check(messages.clone(), &model).await?;

        let req = ChatCompletionRequest::new(messages)
            .with_detect_token(&detect.detect_token)
            .with_model(Some(&model));

        let reply = self.chat().complete(req).await?;

        Ok(DetectAndChatResult {
            detect_token: detect.detect_token,
            is_deviation: detect.is_deviation,
            detect_msg: detect.msg,
            reply: Some(reply),
        })
    }

    /// 一键检测 + 非流式对话（带自定义 Builder 配置）
    ///
    /// 允许在检测后通过闭包自定义 ChatRequest（如设置 code、temperature 等）。
    pub async fn detect_and_complete_with(
        &self,
        messages: Vec<Message>,
        model: impl Into<String>,
        configure: impl FnOnce(ChatRequestBuilder) -> ChatRequestBuilder,
    ) -> Result<DetectAndChatResult, TangmoteError> {
        let model = model.into();
        let detect = self.detect().check(messages.clone(), &model).await?;

        let builder = ChatRequestBuilder::new(messages)
            .detect_token(&detect.detect_token)
            .model(&model);
        let req = configure(builder).build();

        let reply = self.chat().complete(req).await?;

        Ok(DetectAndChatResult {
            detect_token: detect.detect_token,
            is_deviation: detect.is_deviation,
            detect_msg: detect.msg,
            reply: Some(reply),
        })
    }

    /// 一键检测 + 流式对话（推荐使用）
    ///
    /// 先调用 detect 再启动 SSE 流式对话。
    pub async fn detect_and_stream(
        &self,
        messages: Vec<Message>,
        model: impl Into<String>,
    ) -> Result<ChatStream, TangmoteError> {
        let model = model.into();
        let detect = self.detect().check(messages.clone(), &model).await?;

        let req = ChatCompletionRequest::new(messages)
            .with_detect_token(&detect.detect_token)
            .with_model(Some(&model));

        self.chat().stream(req).await
    }
}