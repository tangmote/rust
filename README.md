# 糖粒 AI Rust SDK

[![Crates.io](https://img.shields.io/crates/v/tangmote-sdk)](https://crates.io/crates/tangmote-sdk)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

糖粒 (Tangmote) API 专业级 Rust SDK，提供完整的多轮对话与话题偏离检测能力。

## 安装

```toml
[dependencies]
tangmote-sdk = "1.0"
tokio = { version = "1", features = ["full"] }
tokio-stream = "0.1"
```

## 快速开始

```rust
use tangmote_sdk::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 创建客户端
    let client = TangmoteClient::new("your-api-key")?;

    // 发送对话
    let resp = client.chat().complete(
        ChatRequestBuilder::new(vec![Message::user("你好，请介绍一下 Rust")])
    ).await?;

    println!("{}", resp.choices[0].message.content);
    Ok(())
}
```

## 核心概念

糖粒 API 的设计理念是 **"先检测，再对话"**。每次 AI 对话前，系统先判断用户消息是否偏离了对话主线，再将检测结果注入对话补全流程。

### 调用流程

```
用户消息 → 话题偏离检测 → AI 对话补全 → 返回结果
          POST /api/deviation/detect    POST /api/chat/completions
```

## 主要功能

### 1. 初始化客户端

```rust
// 方式一：直接传入 API Key
let client = TangmoteClient::new("sk-xxx")?;

// 方式二：从环境变量 TANGMOTE_API_KEY 读取
let client = TangmoteClient::from_env()?;

// 方式三：自定义配置
let client = TangmoteClient::builder()
    .api_key("sk-xxx")
    .base_url("https://apix.tangmote.com")
    .timeout(120)
    .connect_timeout(10)
    .build()?;
```

### 2. 非流式对话

```rust
let req = ChatRequestBuilder::new(vec![
    Message::user("推荐几本 Rust 入门书籍"),
])
.model("tangmote-4.5.5")
.temperature(0.7)
.max_tokens(1024);

let resp = client.chat().complete(req).await?;
for choice in &resp.choices {
    println!("{}", choice.message.content);
}
```

### 3. 流式对话 (SSE)

```rust
use tokio_stream::StreamExt;

let req = ChatRequestBuilder::new(vec![
    Message::user("用 Rust 实现一个 HTTP 服务器"),
]);

let mut stream = client.chat().stream(req).await?;
while let Some(chunk) = stream.next().await {
    match chunk {
        Ok(c) => {
            for choice in &c.choices {
                if let Some(ref content) = choice.delta.content {
                    print!("{}", content);
                }
            }
        }
        Err(e) => eprintln!("错误: {}", e),
    }
}
```

### 4. 话题偏离检测 + 对话

```rust
let messages = vec![
    Message::user("推荐几本 AI 相关的书"),
    Message::assistant("推荐《深度学习》..."),
    Message::user("今天晚饭吃什么？"),
];

// 步骤 1: 检测话题偏离
let detect = client.detect().check(messages.clone(), "tangmote-4.5.5").await?;
println!("是否偏离: {}", detect.is_deviation);

// 步骤 2: 携带 detect_token 进行对话
let req = ChatRequestBuilder::new(messages)
    .detect_token(detect.detect_token);

let resp = client.chat().complete(req).await?;
println!("AI: {}", resp.choices[0].message.content);
```

### 5. 使用预设场景模块

糖粒平台提供 18 个预设场景，覆盖生活助手各领域：

```rust
use tangmote_sdk::modules::life_assistant;

let req = ChatRequestBuilder::new(vec![
    Message::user("我心情很低落，怎么调节？"),
])
.code(life_assistant::EMOTION_REGULATION);  // 情绪调节

let resp = client.chat().complete(req).await?;
```

| 常量 | 场景 |
|------|------|
| `HOME_DAILY` | 居家日常 |
| `HANDICRAFT_REPAIR` | 手工与修理 |
| `HABIT_BUILDING` | 个人习惯养成 |
| `APPLIANCE_REPAIR` | 电器/设备检修 |
| `WEATHER_TRAVEL` | 天气与出行适配 |
| `OUTFIT_WOMEN` | 穿搭（女版） |
| `TRAVEL` | 出行旅游 |
| `CONSUMPTION_FINANCE` | 消费与理财 |
| `DRESSING_STYLE` | 穿衣打扮 |
| `PET_CARE` | 宠物照料 |
| `PLANT_CARE` | 绿植养护 |
| `EMOTION_REGULATION` | 情绪调节 |
| `HEALTH_ASSESSMENT` | 身体状况初判 |
| `HEALTH_EXERCISE` | 健康运动 |
| `DIET_HEALTH` | 饮食健康 |
| `PERSON_PLACE_RECOGNITION` | 人与场所识别 |
| `SOCIAL_WISDOM` | 人情世故 |
| `RELATIONSHIP_EMOTION` | 人际关系与情感 |

## API 参考

### TangmoteClient

| 方法 | 说明 |
|------|------|
| `new(api_key)` | 使用 API Key 创建客户端 |
| `from_env()` | 从 `TANGMOTE_API_KEY` 环境变量创建 |
| `builder()` | 获取 Builder 进行自定义配置 |
| `chat()` | 获取对话补全模块 |
| `detect()` | 获取话题检测模块 |

### ChatRequestBuilder

| 方法 | 说明 |
|------|------|
| `code(code)` | 设置提示词编码 |
| `detect_token(token)` | 设置话题检测令牌 |
| `model(model)` | 设置模型名称 |
| `temperature(t)` | 采样温度 (0.0 ~ 2.0) |
| `max_tokens(n)` | 最大输出 token 数 |
| `top_p(p)` | 核采样概率 |
| `reasoning_effort(e)` | 推理力度 |
| `session_id(id)` | 会话 ID（多轮上下文） |
| `build()` | 构建请求对象 |

### 模型常量

| 常量 | 值 |
|------|------|
| `models::TANGMOTE` | `tangmote-4.5.5` |
| `models::DEEPSEEK_CHAT` | `deepseek-chat` |
| `models::DEEPSEEK_REASONER` | `deepseek-reasoner` |

## 错误处理

所有错误统一通过 `TangmoteError` 枚举返回：

```rust
match client.chat().complete(req).await {
    Ok(resp) => { /* 处理成功 */ }
    Err(TangmoteError::Unauthorized) => eprintln!("API Key 无效"),
    Err(TangmoteError::Forbidden) => eprintln!("资源不足"),
    Err(TangmoteError::Api { code, message, .. }) => eprintln!("API 错误 {}: {}", code, message),
    Err(e) => eprintln!("其他错误: {}", e),
}
```

| 错误变体 | 说明 |
|----------|------|
| `Http` | HTTP 请求错误 |
| `Json` | JSON 序列化/反序列化错误 |
| `Api` | API 业务错误 |
| `Unauthorized` | 认证失败 (401) |
| `Forbidden` | 资源不足 (403) |
| `BadRequest` | 参数错误 (400) |
| `ServerError` | 服务器错误 (500) |
| `StreamParse` | SSE 流解析错误 |
| `ApiKeyNotSet` | API Key 未配置 |

## 环境变量

| 变量名 | 说明 | 默认值 |
|--------|------|--------|
| `TANGMOTE_API_KEY` | API 密钥 | - |
| `TANGMOTE_BASE_URL` | API 基础地址 | `https://apix.tangmote.com` |

## 依赖

- **reqwest** — HTTP 客户端（rustls TLS）
- **serde / serde_json** — 序列化/反序列化
- **tokio** — 异步运行时
- **tokio-stream** — 流式处理工具
- **futures-core** — Stream trait
- **thiserror** — 错误派生宏
- **bytes** — 字节缓冲

## 许可证

MIT