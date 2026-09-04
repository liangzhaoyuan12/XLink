// websocket通信协议在本项目中已经彻底废弃
// 所有连接改用http协议进行通信

use axum_extra::TypedHeader;
use serde::{Deserialize, Serialize};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        ConnectInfo,
    },
    response::IntoResponse,
};
use futures_util::{StreamExt, SinkExt};
use std::{net::SocketAddr, collections::HashMap};
use tokio::sync::{mpsc::{UnboundedSender, UnboundedReceiver, unbounded_channel}, Mutex};
use serde_json;
use std::sync::Arc;
use once_cell::sync::Lazy;
use headers::UserAgent;
use tracing::{info, warn, error, debug};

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
            error!(addr = %addr, error = %e, "广播发送失败");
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

    info!(user_agent = %user_agent, addr = %addr, "客户端已连接");
    ws.on_upgrade(move |socket| handle_socket(socket, addr))
}

// -------------------- WebSocket 主处理 --------------------

async fn handle_socket(socket: WebSocket, who: SocketAddr) {
    info!(addr = %who, "WebSocket 连接建立");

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
                        info!(addr = %who, "客户端主动关闭连接");
                        break;
                    }

                    if let Some(config) = parse_config_message(msg, who) {
                        debug!(addr = %who, key = %config.key, value = %config.value, "收到配置消息");
                        handle_config(config, who).await;
                    }
                }
                Err(e) => {
                    error!(addr = %who, error = %e, "客户端异常断开");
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
                        error!(addr = %who, "发送消息失败，连接可能已断开");
                        break;
                    }
                }
                Err(e) => {
                    error!(error = %e, "序列化 Config 失败");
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

    info!(addr = %who, "连接已关闭");
}

// -------------------- 消息解析 --------------------

fn parse_config_message(msg: Message, who: SocketAddr) -> Option<Config> {
    match msg {
        Message::Text(text) => {
            match serde_json::from_str::<Config>(&text) {
                Ok(config) => Some(config),
                Err(e) => {
                    error!(addr = %who, error = %e, "JSON 解析失败");
                    None
                }
            }
        }
        Message::Binary(_) => {
            warn!(addr = %who, "收到不支持的二进制消息");
            None
        }
        Message::Close(c) => {
            info!(addr = %who, close_frame = ?c, "收到关闭请求");
            None
        }
        Message::Ping(v) => {
            debug!(addr = %who, payload = ?v, "收到 ping");
            None
        }
        Message::Pong(v) => {
            debug!(addr = %who, payload = ?v, "收到 pong");
            None
        }
    }
}

// -------------------- 后端处理逻辑 --------------------

async fn handle_config(config: Config, who: SocketAddr) {
    debug!(addr = %who, config = ?config, "处理配置");
    // 这里可以执行数据库写入、状态更新等操作

    match config.key.as_str() {
        // 处理commands指令
        "commands" => {

            match config.value.as_str() {
                "get_console" => {
                    get_console_ws().await;
                }
                "get_volume" => {
                    _get_volume().await;
                }
                "get_video_code_rate" => {
                    _get_video_code_rate().await;
                }
                "get_audio_code_rate" => {
                    _get_audio_code_rate().await;
                }
                "get_video_available" => {
                    _get_video_available().await;
                }
                "get_audio_available" => {
                    _get_audio_available().await;
                }
                "get_turn" => {
                    _get_turn().await;
                }
                // 改用http协议, 此处作废
                // "stream_start" => {
                //     _stream_start().await;
                // }
                // "close" => {
                //     _close().await;
                // }
                "db_delete_all" => {
                    _db_delete_all().await;
                }

                // 处理commands未匹配指令
                _ => {
                    warn!(addr = %who, config = ?config, "收到未知指令");
                }

            }
        }

        // 处理非commands指令
        _ => {
            match config.key.as_str() {
                "console_id" => {
                    save_console_id(&config.value).await;
                }
                "volume" => {
                    save_volume(&config.value).await;
                }
                "video_code_rate" => {
                    save_video_code_rate(&config.value).await;
                }
                "audio_code_rate" => {
                    save_audio_code_rate(&config.value).await;
                }
                "video_available" => {
                    save_video_available(&config.value).await;
                }
                "audio_available" => {
                    save_audio_available(&config.value).await;
                }
                "turn_server" => {
                    save_turn_server(&config.value).await;
                }

                // 处理未匹配指令
                _ => {
                    warn!(addr = %who, config = ?config, "收到未知指令");
                }
            }
        }
    }
    // 暂时将所有发送的所有数据进行原地返回
    send_config(config).await;
}


// -------------------- 存放commands指令响应函数 --------------------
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
    tracing::debug!("get_console_ws: 获取控制台列表");
    let console = get_console().await
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, "Failed to get console list");
            Vec::new()
        });
    let console_list = ConsoleList { console };
    let console_str = serde_json::to_string(&console_list)
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, "Failed to serialize console list");
            "{}".to_string()
        });
    send_config(Config {
        key: "console_list".to_string(),
        value: console_str,
    }).await;
}
use crate::media::volume::get_volume;
async fn _get_volume() {
    tracing::debug!("_get_volume: 获取音量");
    let volume = get_volume().await;
    send_config(Config 
        {
            key: "volume".to_string(),
            value: volume.to_string()
        }
    ).await;
}
// 单位: kbps
use crate::web_rtc::code_rate::get_video_code_rate;
async fn _get_video_code_rate() {
    tracing::debug!("_get_video_code_rate: 获取视频码率");
    let video_code_rate = get_video_code_rate().await;
    send_config(Config {
        key: "video_code_rate".to_string(),
        value: video_code_rate.to_string(),
    }).await;
}
// 单位: kbps
use crate::web_rtc::code_rate::get_audio_code_rate;
async fn _get_audio_code_rate() {
    tracing::debug!("_get_audio_code_rate: 获取音频码率");
    let audio_code_rate = get_audio_code_rate().await;
    send_config(Config {
        key: "audio_code_rate".to_string(),
        value: audio_code_rate.to_string(),
    }).await;
}
use crate::media::media_ctrl::get_video_available;
async fn _get_video_available() {
    tracing::debug!("_get_video_available: 获取视频可用性");
    let video_available = get_video_available().await;
    send_config(Config {
        key: "video_available".to_string(),
        value: video_available.to_string()
    }).await;
}
use crate::media::media_ctrl::get_audio_available;
async fn _get_audio_available() {
    tracing::debug!("_get_audio_available: 获取音频可用性");
    let audio_available = get_audio_available().await;
    send_config(Config {
        key: "audio_available".to_string(),
        value: audio_available.to_string()
    }).await;
}

#[derive(Debug, Serialize, Deserialize)]
struct turn_server {
    server: String,
    username: String,
    password: String,
}
/**
 * 通信格式:
 * 发送和接收都是这个格式
 * {
 *   "key": "turn_server",
 *   "value": "{\"server\":\"turn:turn.xlink.cn:3478\",\"username\":\"xlink\",\"password\":\"xlink\"}"
 * }
 */
use crate::web_rtc::turn::TurnServerConfig;
async fn _get_turn() {
    tracing::debug!("_get_turn: 获取 TURN 配置");
    if let Some(turn) = TurnServerConfig::get().await {
        let _turn_server = turn_server {
            server: turn.server,
            username: turn.username,
            password: turn.password,
        };
        let turn_server_str = serde_json::to_string(&_turn_server)
            .unwrap_or_else(|e| {
                tracing::error!(error = %e, "Failed to serialize turn server config");
                "{}".to_string()
            });
        send_config(Config {
            key: "turn_server".to_string(),
            value: turn_server_str,
        }).await;
    } else {
        send_config(Config {
            key: "turn_server".to_string(),
            value: "null".to_string(),
        }).await;
    }
}
// use crate::web_rtc::init::init;
// async fn _stream_start() {
//     init().await.unwrap();
// }
// use crate::web_rtc::close::close;
// async fn _close() {
//     close().await;
// }
use crate::db::db_delete::db_delete_all;
async fn _db_delete_all() {
    tracing::warn!("_db_delete_all: 清空数据库");
    db_delete_all().await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to delete all database records"));
}
// -------------------- 存放非commands指令响应函数 --------------------
use crate::api::get_session_id::get_session_id;
async fn save_console_id(console_id: &str) {
    tracing::debug!(console_id = %console_id, "save_console_id");
    get_session_id(Some(console_id.to_string())).await
        .unwrap_or_else(|e| { tracing::error!(error = %e, "Failed to get session_id"); String::new() });
}
use crate::media::volume::set_volume;
async fn save_volume(volume: &str) {
    tracing::debug!(volume = %volume, "save_volume");
    set_volume(volume.parse::<u8>().unwrap_or_else(|e| {
        tracing::error!(error = %e, "Failed to parse volume");
        100
    })).await;
}
use crate::web_rtc::code_rate::set_video_code_rate;
async fn save_video_code_rate(video_code_rate: &str) {
    tracing::debug!(rate = %video_code_rate, "save_video_code_rate");
    set_video_code_rate(video_code_rate.parse::<u32>().unwrap_or_else(|e| {
        tracing::error!(error = %e, "Failed to parse video_code_rate");
        20 * 1024
    })).await;
}
use crate::web_rtc::code_rate::set_audio_code_rate;
async fn save_audio_code_rate(audio_code_rate: &str) {
    tracing::debug!(rate = %audio_code_rate, "save_audio_code_rate");
    set_audio_code_rate(audio_code_rate.parse::<u32>().unwrap_or_else(|e| {
        tracing::error!(error = %e, "Failed to parse audio_code_rate");
        64
    })).await;
}
use crate::media::media_ctrl::set_video_available;
async fn save_video_available(video_available: &str) {
    tracing::debug!(available = %video_available, "save_video_available");
    set_video_available(video_available.parse::<bool>().unwrap_or_else(|e| {
        tracing::error!(error = %e, "Failed to parse video_available");
        false
    })).await;
}
use crate::media::media_ctrl::set_audio_available;
async fn save_audio_available(audio_available: &str) {
    tracing::debug!(available = %audio_available, "save_audio_available");
    set_audio_available(audio_available.parse::<bool>().unwrap_or_else(|e| {
        tracing::error!(error = %e, "Failed to parse audio_available");
        false
    })).await;
}
/**
 * 通信格式:
 * 发送和接收都是这个格式
 * {
 *   "key": "turn_server",
 *   "value": "{\"server\":\"turn:turn.xlink.cn:3478\",\"username\":\"xlink\",\"password\":\"xlink\"}"
 * }
 */
async fn save_turn_server(turn_server: &str) {
    tracing::debug!(config = %turn_server, "save_turn_server");
    let turn_server: turn_server = serde_json::from_str(turn_server)
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, "Failed to parse turn_server config");
            turn_server {
                server: String::new(),
                username: String::new(),
                password: String::new(),
            }
        });
    TurnServerConfig::set(&turn_server.server, &turn_server.username, &turn_server.password).await;
}
