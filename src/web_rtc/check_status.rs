// 检查会话状态
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration};

pub async fn check_status(peer_connection: &RTCPeerConnection) {
    let status = Arc::new(Mutex::new(false));
    let status_clone = status.clone();
    peer_connection.on_peer_connection_state_change(Box::new(move |state| {
        println!("🔍 PeerConnection 状态变化: {:?}", state);
        match state {
            RTCPeerConnectionState::Closed => {
                println!("🚪 连接已关闭");
            }
            RTCPeerConnectionState::Disconnected => {
                println!("🔌 连接断开");
            }
            RTCPeerConnectionState::Failed => {
                println!("❌ 连接失败");
            }
            RTCPeerConnectionState::Connected => {
                println!("🔗 连接成功");
                *status_clone.lock().unwrap() = true;
            }
            RTCPeerConnectionState::Connecting => {
                println!("🔄 连接中");
            }
            RTCPeerConnectionState::New => {
                println!("🔄 初始化中");
            }
            RTCPeerConnectionState::Unspecified => {
                println!("🔄 未定义状态");
            }
        }
        return Box::pin(async {});
    }));
    loop {
        if(*status.lock().unwrap()){
            println!("🔗 连接成功");
            break;
        }
        // 避免异步阻塞
        sleep(Duration::from_millis(500)).await;
    }
}