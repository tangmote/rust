//! 话题偏离检测模块
//!
//! 在每次 AI 对话之前判断最新一条用户消息是否偏离了之前的对话话题。
//! 返回 `detect_token` 用于后续 `/api/chat/completions` 调用。
//!
//! # 示例
//!
//! ```no_run
//! use tangmote_sdk::prelude::*;
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let client = TangmoteClient::new("sk-xxx")?;
//!
//! let messages = vec![
//!     Message::user("推荐几本 AI 相关的书"),
//!     Message::assistant("推荐《深度学习》..."),
//!     Message::user("今天晚饭吃什么？"),
//! ];
//!
//! let detect = client.detect().check(messages, models::TANGMOTE).await?;
//! println!("偏离: {}, token: {}", detect.is_deviation, detect.detect_token);
//! # Ok(())
//! # }
//! ```

use crate::client::TangmoteClient;
use crate::error::TangmoteError;
use crate::types::{DetectData, DetectRequest, DetectResponse, Message};

/// 话题偏离检测模块入口
pub struct Detect<'a> {
    client: &'a TangmoteClient,
}

impl<'a> Detect<'a> {
    pub(crate) fn new(client: &'a TangmoteClient) -> Self {
        Self { client }
    }

    /// 执行话题偏离检测
    ///
    /// # 参数
    ///
    /// - `messages`: 当前完整对话上下文
    /// - `model`: 检测使用的模型（如 `"tangmote-4.5.5"`）
    ///
    /// # 返回
    ///
    /// `DetectData` 包含 `detect_token` 和 `is_deviation`
    pub async fn check(
        &self,
        messages: Vec<Message>,
        model: impl Into<String>,
    ) -> Result<DetectData, TangmoteError> {
        let req = DetectRequest::new(messages, model);
        let resp: DetectResponse =
            self.client.post_json("/api/deviation/detect", &req).await?;

        if resp.success {
            resp.data.ok_or_else(|| {
                TangmoteError::ResponseParse("检测响应缺少 data 字段".to_string())
            })
        } else {
            Err(TangmoteError::from_api_response(
                resp.code,
                resp.message,
                None,
                resp.request_id,
            ))
        }
    }
}