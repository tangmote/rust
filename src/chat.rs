//! 对话补全模块
//!
//! 支持非流式（JSON）和流式（SSE）两种调用模式。
//!
//! # 示例 - 非流式
//!
//! ```no_run
//! use tangmote_sdk::prelude::*;
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let client = TangmoteClient::new("sk-xxx")?;
//!
//! let req = ChatCompletionRequest::new(vec![
//!     Message::user("推荐几本 AI 相关的书"),
//! ]);
//!
//! let resp = client.chat().complete(req).await?;
//! println!("{}", resp.choices[0].message.content);
//! # Ok(())
//! # }
//! ```
//!
//! # 示例 - 流式
//!
//! ```no_run
//! use tangmote_sdk::prelude::*;
//! use tokio_stream::StreamExt;
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let client = TangmoteClient::new("sk-xxx")?;
//!
//! let req = ChatCompletionRequest::new(vec![
//!     Message::user("用 Rust 写一个 Hello World"),
//! ]);
//!
//! let mut stream = client.chat().stream(req).await?;
//! while let Some(chunk) = stream.next().await {
//!     match chunk {
//!         Ok(chunk) => {
//!             for choice in &chunk.choices {
//!                 if let Some(ref content) = choice.delta.content {
//!                     print!("{}", content);
//!                 }
//!             }
//!         }
//!         Err(e) => eprintln!("流式错误: {}", e),
//!     }
//! }
//! # Ok(())
//! # }
//! ```

use crate::client::TangmoteClient;
use crate::error::TangmoteError;
use crate::types::{
    ChatCompletionData, ChatCompletionRequest, ChatCompletionResponse, StreamChunk,
};
use bytes::Bytes;
use futures_core::stream::Stream;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 对话补全请求构建器
///
/// 提供链式 API 构建请求参数。
///
/// # 示例
///
/// ```no_run
/// use tangmote_sdk::prelude::*;
/// let req = ChatRequestBuilder::new(vec![Message::user("你好")])
///     .model(models::TANGMOTE)
///     .code("1779364163441-MKYFOv9w-7ea93514")
///     .temperature(0.7)
///     .max_tokens(1024)
///     .build();
/// ```
#[derive(Debug, Clone)]
pub struct ChatRequestBuilder {
    req: ChatCompletionRequest,
}

impl ChatRequestBuilder {
    /// 创建新的 Builder
    pub fn new(messages: Vec<crate::types::Message>) -> Self {
        Self {
            req: ChatCompletionRequest::new(messages),
        }
    }

    /// 设置提示词编码
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.req.code = Some(code.into());
        self
    }

    /// 设置话题检测令牌
    pub fn detect_token(mut self, token: impl Into<String>) -> Self {
        self.req.detect_token = Some(token.into());
        self
    }

    /// 设置模型名称
    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.req.model = Some(model.into());
        self
    }

    /// 设置是否流式输出（会被 `stream()` 和 `complete()` 方法自动覆盖）
    pub fn stream_option(mut self, stream: bool) -> Self {
        self.req.stream = Some(stream);
        self
    }

    /// 设置采样温度 (0.0 ~ 2.0)
    pub fn temperature(mut self, t: f64) -> Self {
        self.req.temperature = Some(t);
        self
    }

    /// 设置最大输出 token 数
    pub fn max_tokens(mut self, n: u32) -> Self {
        self.req.max_tokens = Some(n);
        self
    }

    /// 设置核采样 top_p
    pub fn top_p(mut self, p: f64) -> Self {
        self.req.top_p = Some(p);
        self
    }

    /// 设置推理力度
    pub fn reasoning_effort(mut self, effort: impl Into<String>) -> Self {
        self.req.reasoning_effort = Some(effort.into());
        self
    }

    /// 设置会话 ID（多轮对话上下文追踪）
    pub fn session_id(mut self, id: impl Into<String>) -> Self {
        self.req.session_id = Some(id.into());
        self
    }

    /// 构建请求（用于直接调用 API）
    pub fn build(self) -> ChatCompletionRequest {
        self.req
    }
}

impl From<ChatRequestBuilder> for ChatCompletionRequest {
    fn from(builder: ChatRequestBuilder) -> Self {
        builder.req
    }
}

/// 对话补全模块入口
pub struct Chat<'a> {
    client: &'a TangmoteClient,
}

impl<'a> Chat<'a> {
    pub(crate) fn new(client: &'a TangmoteClient) -> Self {
        Self { client }
    }

    /// 非流式对话补全
    ///
    /// 支持传入 `ChatCompletionRequest` 或 `ChatRequestBuilder`
    pub async fn complete(
        &self,
        req: impl Into<ChatCompletionRequest>,
    ) -> Result<ChatCompletionData, TangmoteError> {
        let mut req = req.into();
        req.stream = Some(false);

        let resp: ChatCompletionResponse =
            self.client.post_json("/api/chat/completions", &req).await?;

        if resp.success {
            resp.data.ok_or_else(|| {
                TangmoteError::ResponseParse("响应缺少 data 字段".to_string())
            })
        } else {
            Err(TangmoteError::Api {
                code: resp.code,
                message: resp.message,
                detail: None,
                request_id: resp.request_id,
            })
        }
    }

    /// 流式对话补全（SSE）
    ///
    /// 返回 Stream，每次 yield 一个 `StreamChunk`
    pub async fn stream(
        &self,
        req: impl Into<ChatCompletionRequest>,
    ) -> Result<ChatStream, TangmoteError> {
        let mut req = req.into();
        req.stream = Some(true);

        let resp = self.client.post_stream("/api/chat/completions", &req).await?;
        let byte_stream = Box::pin(resp.bytes_stream());

        Ok(ChatStream {
            inner: byte_stream,
            buffer: String::new(),
            done: false,
        })
    }
}

/// SSE 流式响应 Stream
///
/// 实现 `futures_core::Stream` trait，每次 poll 产生一个 `StreamChunk`
pub struct ChatStream {
    inner: Pin<Box<dyn Stream<Item = reqwest::Result<Bytes>> + Send>>,
    buffer: String,
    done: bool,
}

impl Stream for ChatStream {
    type Item = Result<StreamChunk, TangmoteError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.done {
            return Poll::Ready(None);
        }

        loop {
            // 先尝试从 buffer 中解析完整的事件
            if let Some(event_end) = self.buffer.find("\n\n") {
                let event = self.buffer[..event_end].to_string();
                self.buffer = self.buffer[event_end + 2..].to_string();

                match parse_sse_event(&event) {
                    Ok(Some(chunk)) => return Poll::Ready(Some(Ok(chunk))),
                    Ok(None) => {
                        // 空事件或 session 事件，跳过继续
                        continue;
                    }
                    Err(e) => return Poll::Ready(Some(Err(e))),
                }
            }

            // 从底层流读取更多数据
            let poll = self.inner.as_mut().poll_next(cx);
            match poll {
                Poll::Ready(Some(Ok(bytes))) => {
                    let chunk_str = String::from_utf8_lossy(&bytes);
                    self.buffer.push_str(&chunk_str);
                    // 继续循环解析
                    continue;
                }
                Poll::Ready(Some(Err(e))) => {
                    return Poll::Ready(Some(Err(TangmoteError::Http(e))));
                }
                Poll::Ready(None) => {
                    // 底层流结束，标记完成
                    self.done = true;
                    if self.buffer.trim().is_empty() {
                        return Poll::Ready(None);
                    }
                    // 尝试解析剩余 buffer，但不再读取新数据
                    return match parse_sse_event(&self.buffer) {
                        Ok(Some(chunk)) => Poll::Ready(Some(Ok(chunk))),
                        _ => Poll::Ready(None),
                    };
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// 解析单条 SSE 事件
/// 返回 `Ok(Some(chunk))` 表示内容块，`Ok(None)` 表示需跳过的事件（session 事件、空事件、[DONE]）
fn parse_sse_event(event: &str) -> Result<Option<StreamChunk>, TangmoteError> {
    let mut data_str = String::new();
    let mut is_done = false;

    for line in event.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(value) = line.strip_prefix("data: ") {
            if value == "[DONE]" {
                is_done = true;
                continue;
            }
            data_str.push_str(value);
        }
    }

    if is_done {
        // [DONE] 标记，流结束
        return Ok(None);
    }

    if data_str.is_empty() {
        return Ok(None);
    }

    let chunk: StreamChunk = serde_json::from_str(&data_str).map_err(|e| {
        TangmoteError::StreamParse(format!("SSE 数据解析失败: {}, 数据: {}", e, data_str))
    })?;

    // 跳过 session 事件，不是内容块
    if chunk.is_session_event() {
        return Ok(None);
    }

    Ok(Some(chunk))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_sse_event_data() {
        let event = "data: {\"id\":\"chatcmpl-123\",\"object\":\"chat.completion.chunk\",\"created\":1717000000,\"model\":\"tangmote-4.5.5\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"你好\"},\"finish_reason\":null}]}\n\n";
        let result = parse_sse_event(event);
        assert!(result.is_ok());
        let chunk = result.unwrap();
        assert!(chunk.is_some());
        let chunk = chunk.unwrap();
        assert_eq!(chunk.id, "chatcmpl-123");
        assert_eq!(chunk.choices[0].delta.content.as_deref(), Some("你好"));
    }

    #[test]
    fn test_parse_sse_done() {
        let event = "data: [DONE]\n\n";
        let result = parse_sse_event(event);
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }
}