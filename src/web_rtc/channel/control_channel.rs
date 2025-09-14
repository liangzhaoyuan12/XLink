use std::sync::Arc;
use serde_json::json;
use webrtc::data_channel::RTCDataChannel;
use super::message_channel::IS_ACK;
use tokio::time::{sleep, Duration};
use crate::controller::channel::CONNECT_STATUS_CHANNEL;

// 在message通道获得握手应答后初始化
// 先发送授权请求
// 发送手柄连接状态(未连接)
// 延迟500ms (我也不知道为什么)
// 发送手柄连接状态(已连接)
// 接下来监听手柄连接状态
// 只有在连接状态变更的时候才需要发送变更状态
pub async fn control_channel_init(control_channel: Arc<RTCDataChannel>) {
    // 等待message通道握手完成
    loop {
        if unsafe { IS_ACK } {
            break;
        }
        // 防止异步阻塞
        sleep(Duration::from_millis(100)).await;
    }

    let authorizationRequest = json!(
        {
            "message": "authorizationRequest",
            "accessKey": "4BDB3609-C1F1-4195-9B37-FEFF45DA8B8E"
        }
    ).to_string();

    control_channel.send_text(authorizationRequest).await.unwrap();
    control_channel.send_text(gamepad_disconnect()).await.unwrap();
    sleep(Duration::from_millis(500)).await;
    control_channel.send_text(gamepad_connect()).await.unwrap();

    let mut rx = &CONNECT_STATUS_CHANNEL.1;
    tokio::spawn(
        async move{
            loop {
                if let Some(status) = rx.lock().await.recv().await {
                    if(status == "controller connected") {
                        control_channel.send_text(gamepad_connect()).await.unwrap();
                    } else if (status == "controller disconnected") {
                        control_channel.send_text(gamepad_disconnect()).await.unwrap();
                    }
                }
            }
        }
    );
    // 接下来将在异步任务自动处理手柄状态的变更事件



}

fn gamepad_connect() -> String{
    let json = json!(
        {
            "message": "gamepadChanged",
            "gamepadIndex": 0,
            "wasAdded": true
        }
    ).to_string();
    return json;
}
fn gamepad_disconnect() -> String {
    let json = json!(
        {
            "message": "gamepadChanged",
            "gamepadIndex": 0,
            "wasAdded": false
        }
    ).to_string();
    return json;
}