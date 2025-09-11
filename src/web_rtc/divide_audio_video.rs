use webrtc::peer_connection::RTCPeerConnection;
use webrtc::rtp_transceiver::rtp_codec::RTPCodecType;
use super::send_rtp_to_udp::send_rtp_to_udp;
use super::*;
pub async fn divide_audio_video(peer_connection: &RTCPeerConnection) {

    peer_connection.on_track(Box::new(move |track, receiver, sender| {
        let kind = track.kind();
        let track_clone = track.clone();

        tokio::spawn(async move {
            let codec = track_clone.codec();
            println!("🎧 收到 {:?} 轨道", kind);
            println!("📦 编码格式: {}", codec.capability.mime_type);

            match kind {
                RTPCodecType::Audio => {
                    // 音频轨道
                    send_rtp_to_udp(track_clone, audio_addr).await;
                }
                RTPCodecType::Video => {
                    // 视频轨道
                    send_rtp_to_udp(track_clone, video_addr).await;
                }
                _ => {
                    // 未指定
                    println!("不支持的轨道类型: {:?}", kind);
                }
            }
        });
        return Box::pin(async{});
    })
    
);
    
}