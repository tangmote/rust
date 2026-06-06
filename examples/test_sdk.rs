use tangmote_sdk::prelude::*;
use tokio_stream::StreamExt;

fn truncate(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}

const API_KEY: &str = "ak_y_NeKt00xEUUA6SLWGSXnlyG49w3z6EWYP38Wo9DGx0";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== 糖粒 AI Rust SDK 测试 ===\n");
    let client = TangmoteClient::new(API_KEY)?;

    // ── 测试 1: 一键检测 + 非流式对话 ──
    println!("── 测试 1: detect_and_complete（一键检测+对话）──");
    match client.detect_and_complete(
        vec![Message::user("说一句 Rust 名言")],
        models::TANGMOTE,
    ).await {
        Ok(resp) => {
            println!("  is_deviation: {}", resp.is_deviation);
            println!("  session_id: {:?}", resp.reply.as_ref().and_then(|r| r.session_id.as_ref()));
            println!("  model: {}", resp.reply.as_ref().map(|r| &*r.model).unwrap_or("N/A"));
            if let Some(reply) = &resp.reply {
                println!("  AI: {}", reply.choices[0].message.content);
                println!("  finish_reason: {}\n", reply.choices[0].finish_reason);
            }
        }
        Err(e) => eprintln!("  FAIL: {}\n", e),
    }

    // ── 测试 2: 一键检测 + 预设模块 ──
    println!("── 测试 2: detect_and_complete_with（预设模块-情绪调节）──");
    match client.detect_and_complete_with(
        vec![Message::user("我心情不好，怎么办？")],
        models::TANGMOTE,
        |b| b.code(modules::life_assistant::EMOTION_REGULATION),
    ).await {
        Ok(resp) => {
            println!("  is_deviation: {}", resp.is_deviation);
            if let Some(reply) = &resp.reply {
                let content = &reply.choices[0].message.content;
                println!("  AI: {}...", truncate(content, 200));
                println!("  finish_reason: {}\n", reply.choices[0].finish_reason);
            }
        }
        Err(e) => eprintln!("  FAIL: {}\n", e),
    }

    // ── 测试 3: 话题偏离检测（手动流程） ──
    println!("── 测试 3: 话题偏离检测（手动流程）──");
    let messages = vec![
        Message::user("推荐几本 Rust 编程书"),
        Message::assistant("推荐《Rust 程序设计》《Rust 权威指南》等。"),
        Message::user("今天晚饭吃什么？"),
    ];
    match client.detect().check(messages.clone(), models::TANGMOTE).await {
        Ok(detect) => {
            println!("  is_deviation: {}", detect.is_deviation);
            println!("  detect_token: {}...", truncate(&detect.detect_token, 40));
            if let Some(msg) = &detect.msg {
                println!("  msg: {}", msg);
            }

            // 携带 detect_token 继续对话
            let req = ChatRequestBuilder::new(messages)
                .detect_token(&detect.detect_token)
                .model(models::TANGMOTE);
            match client.chat().complete(req).await {
                Ok(reply) => {
                    let content = &reply.choices[0].message.content;
                    println!("  AI: {}...", truncate(content, 150));
                    println!("  finish_reason: {}\n", reply.choices[0].finish_reason);
                }
                Err(e) => eprintln!("  FAIL: {}\n", e),
            }
        }
        Err(e) => eprintln!("  FAIL: {}\n", e),
    }

    // ── 测试 4: 一键检测 + SSE 流式对话 ──
    println!("── 测试 4: detect_and_stream（一键检测+流式）──");
    match client.detect_and_stream(
        vec![Message::user("用一句话介绍 Rust 的所有权系统")],
        models::TANGMOTE,
    ).await {
        Ok(mut stream) => {
            print!("  AI: ");
            let mut full = String::new();
            while let Some(chunk) = stream.next().await {
                match chunk {
                    Ok(c) => {
                        for choice in &c.choices {
                            if let Some(ref content) = choice.delta.content {
                                print!("{}", content);
                                full.push_str(content);
                            }
                        }
                    }
                    Err(e) => eprintln!("\n  流错误: {}", e),
                }
            }
            println!("\n  (流式完成, 共 {} 字符)\n", full.len());
        }
        Err(e) => eprintln!("  FAIL: {}\n", e),
    }

    // ── 测试 5: 多轮对话 ──
    println!("── 测试 5: 多轮对话 ──");
    let session_id = "rust-test-session-001";
    let msgs1 = vec![Message::user("我叫小明")];
    match client.detect_and_complete(msgs1.clone(), models::TANGMOTE).await {
        Ok(resp) => {
            let reply1 = resp.reply.unwrap();
            println!("  第1轮: {}", reply1.choices[0].message.content);

            let msgs2 = vec![
                Message::user("我叫小明"),
                Message::assistant(reply1.choices[0].message.content.clone()),
                Message::user("我叫什么名字？"),
            ];
            let detect = client.detect().check(msgs2.clone(), models::TANGMOTE).await?;
            let req = ChatRequestBuilder::new(msgs2)
                .detect_token(&detect.detect_token)
                .model(models::TANGMOTE)
                .session_id(session_id);
            match client.chat().complete(req).await {
                Ok(reply2) => {
                    println!("  第2轮: {}", reply2.choices[0].message.content);
                    println!("  session_id: {:?}\n", reply2.session_id);
                }
                Err(e) => eprintln!("  第2轮 FAIL: {}\n", e),
            }
        }
        Err(e) => eprintln!("  第1轮 FAIL: {}\n", e),
    }

    println!("=== 全部测试完成 ===");
    Ok(())
}