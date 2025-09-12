use super::*;
use serde::{Deserialize, Serialize};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade, CloseFrame},
        ConnectInfo,
    },
    response::IntoResponse,
};
use bytes::Bytes;
use futures_util::{StreamExt, SinkExt};
use std::{net::SocketAddr, collections::HashMap};
use tokio::sync::{mpsc::{UnboundedSender, UnboundedReceiver, unbounded_channel}, Mutex};
use serde_json;
use std::sync::Arc;
use once_cell::sync::Lazy;
use headers::UserAgent;

// -------------------- 数据结构 --------------------

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    pub key: String,
    pub value: String,
}

// -------------------- 全局发送器 --------------------
// 用于广播消息给所有连接的客户端

static CONFIG_DISPATCHER: Lazy<Arc<Mutex<HashMap<SocketAddr, UnboundedSender<Config>>>>> =
    Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));

pub async fn send_config(config: Config) {
    let dispatcher = CONFIG_DISPATCHER.lock().await;
    for (addr, sender) in dispatcher.iter() {
        if let Err(e) = sender.send(config.clone()) {
            println!("❌ 广播给 {addr} 失败: {e}");
        }
    }
}

// -------------------- WebSocket 接入 --------------------

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    user_agent: Option<TypedHeader<UserAgent>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> impl IntoResponse {
    let user_agent = user_agent
        .map(|TypedHeader(ua)| ua.to_string())
        .unwrap_or_else(|| "Unknown browser".to_string());

    println!("✅ `{user_agent}` at {addr} connected.");
    ws.on_upgrade(move |socket| handle_socket(socket, addr))
}

// -------------------- WebSocket 主处理 --------------------

async fn handle_socket(socket: WebSocket, who: SocketAddr) {
    println!("🔗 WebSocket 连接建立：{who}");

    let (mut ws_sender, mut ws_receiver) = socket.split();
    let (config_tx, mut config_rx): (UnboundedSender<Config>, UnboundedReceiver<Config>) = unbounded_channel();

    {
        let mut dispatcher = CONFIG_DISPATCHER.lock().await;
        dispatcher.insert(who, config_tx);
    }

    // 接收前端消息
    let recv_task = tokio::spawn(async move {
        while let Some(result) = ws_receiver.next().await {
            match result {
                Ok(msg) => {
                    if let Message::Close(_) = msg {
                        println!("❎ 客户端 {who} 主动关闭连接");
                        break;
                    }

                    if let Some(config) = parse_config_message(msg, who) {
                        println!("📥 收到来自 {who} 的 Config：key = {}, value = {}", config.key, config.value);
                        handle_config(config, who).await;
                    }
                }
                Err(e) => {
                    println!("❌ 客户端 {who} 异常断开: {e}");
                    break;
                }
            }
        }
    });

    // 发送后端消息
    let send_task = tokio::spawn(async move {
        while let Some(config) = config_rx.recv().await {
            match serde_json::to_string(&config) {
                Ok(json) => {
                    if ws_sender.send(Message::Text(json.into())).await.is_err() {
                        println!("❌ 发送给 {who} 失败，连接可能已断开");
                        break;
                    }
                }
                Err(e) => {
                    println!("❌ 序列化 Config 失败: {e}");
                }
            }
        }
    });

    tokio::select! {
        _ = recv_task => {},
        _ = send_task => {},
    }

    {
        let mut dispatcher = CONFIG_DISPATCHER.lock().await;
        dispatcher.remove(&who);
    }

    println!("🔚 连接 {who} 已关闭");
}

// -------------------- 消息解析 --------------------

fn parse_config_message(msg: Message, who: SocketAddr) -> Option<Config> {
    match msg {
        Message::Text(text) => {
            match serde_json::from_str::<Config>(&text) {
                Ok(config) => Some(config),
                Err(e) => {
                    println!("❌ 无法解析来自 {who} 的 JSON: {e}");
                    None
                }
            }
        }
        Message::Binary(_) => {
            println!("⚠️ 收到来自 {who} 的二进制消息，但不支持");
            None
        }
        Message::Close(c) => {
            println!("📴 收到来自 {who} 的关闭请求: {:?}", c);
            None
        }
        Message::Ping(v) => {
            println!("📡 收到来自 {who} 的 ping: {:?}", v);
            None
        }
        Message::Pong(v) => {
            println!("📡 收到来自 {who} 的 pong: {:?}", v);
            None
        }
    }
}

// -------------------- 后端处理逻辑 --------------------

async fn handle_config(config: Config, who: SocketAddr) {
    println!("🛠️ 处理来自 {who} 的配置：{:?}", config);
    // 这里可以执行数据库写入、状态更新等操作

    match config.key.as_str() {
        // 处理commands指令
        "commands" => {

            match config.value.as_str() {
                "get_sisu_login_url" => {
                    get_sisu_login_url().await;
                }

                "get_console" => {
                    get_console_ws().await;
                }

                // 处理commands未匹配指令
                _ => {
                    println!("⚠️ 收到来自 {who} 的未知指令：{:?}", config);
                }

            }
        }

        // 处理非commands指令
        _ => {
            match config.key.as_str() {
                "sisu_code" => {
                    save_sisu_code(&config.value).await;
                }
                "sisu_state" => {
                    save_sisu_state(&config.value).await;
                }
                "console_id" => {
                    save_console_id(&config.value).await;
                }

                // 处理未匹配指令
                _ => {
                    println!("⚠️ 收到来自 {who} 的未知指令：{:?}", config);
                }
            }
        }
    }
    // 暂时将所有发送的所有数据进行原地返回
    send_config(config).await;
}

// -------------------- 存放commands指令响应函数 --------------------
use crate::api;
async fn get_sisu_login_url() {
    let redirect_url = api::get_sisu::get_sisu_redirect_url().await.unwrap();
    send_config(Config 
        { 
            key: "sisu_login_url".to_string(), 
            value: redirect_url 
        }).await;
}

// 返回主机列表的json示例
// value里面是字符串, 为了方便直观的查看, 这里的value显示的不是字符串
// 但是在实际的程序中, value应该是一个字符串
// 实际正确的json在下面
// 注意注意注意: 这里的value是字符串, 不是json, 实际值为json字符串
// {
//   "key": "console_list",
//   "value": {
//     "console": [
//       {
//         "id": "F4001D0F950AA28A",
//         "name": "客厅 Xbox",
//         "locale": "zh-Hans-SG",
//         "powerState": "ConnectedStandby",
//         "consoleType": "XboxSeriesS"
//       },
//       {
//         "id": "B123456789ABCDEF",
//         "name": "卧室 Xbox",
//         "locale": "en-US",
//         "powerState": "On",
//         "consoleType": "XboxSeriesX"
//       }
//     ]
//   }
// }
// 
// 正确的json示例
// {
//   "key": "console_list",
//   "value": "{\"console\":[{\"id\":\"F4001D0F950AA28A\",\"name\":\"客厅 Xbox\",\"locale\":\"zh-Hans-SG\",\"powerState\":\"ConnectedStandby\",\"consoleType\":\"XboxSeriesS\"}]}"
// }
use crate::api::get_console::{get_console, Console};
#[derive(Debug, Serialize, Deserialize)]
struct ConsoleList {
    console: Vec<Console>,
}
async fn get_console_ws() {
    let console = get_console().await.unwrap();
    let console_list = ConsoleList { console };
    let console_str = serde_json::to_string(&console_list).unwrap();
    send_config(Config {
        key: "console_list".to_string(),
        value: console_str,
    }).await;
}
// -------------------- 存放非commands指令响应函数 --------------------
use crate::db;

async fn save_sisu_code(sisu_code: &str) {
    db::db_insert::db_insert("sisu_code", sisu_code).await.unwrap();
}
async fn save_sisu_state(sisu_state: &str) {
    db::db_insert::db_insert("sisu_state", sisu_state).await.unwrap();
}
use crate::api::get_session_id::get_session_id;
async fn save_console_id(console_id: &str) {
    get_session_id(Some(console_id.to_string())).await.unwrap();
}