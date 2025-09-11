use std::sync::Arc;

use tokio::net::UdpSocket;
use webrtc::track::track_remote::TrackRemote;

pub async fn send_rtp_to_udp(track: Arc<TrackRemote>, target_addr: &str) {
    
    let socket  = UdpSocket::bind("0.0.0.0:0").await.unwrap();
    socket.connect(target_addr).await.unwrap();

    loop {
        match track.read_rtp().await {
            Ok(packet) => {
                socket.send(&packet.0.payload).await.unwrap();
            }
            Err(err) => {
                println!("❌ RTP 读取失败: {:?}", err);
                break;
            }
        }
    }
}