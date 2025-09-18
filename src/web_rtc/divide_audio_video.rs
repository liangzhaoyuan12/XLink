// 分离音频和视频, 并且分别发送到不同端口
// 并且生成可供给fplay使用的sdp文件
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::rtp_transceiver::rtp_codec::RTPCodecType;
use super::send_rtp_to_udp::send_rtp_to_udp;
use crate::media::sdp::generate_sdp;
use anyhow::Result;
use crate::web_rtc::audio_addr;
use crate::web_rtc::video_addr;

pub async fn divide_audio_video(peer_connection: &RTCPeerConnection) {

    peer_connection.on_track(Box::new(move |track, receiver, sender| {
        let kind = track.kind();
        let track_clone = track.clone();

        tokio::spawn(async move {
            let codec = track_clone.codec();
            println!("🎧 收到 {:?} 轨道", kind);
            println!("📦 编码格式: {}", codec.capability.mime_type);
            let sdp = generate_sdp(&codec.capability.mime_type, codec.payload_type).unwrap();
            match kind {
                RTPCodecType::Audio => {
                    // 音频轨道
                    write_to_sdp_file(codec_type::Audio, sdp).unwrap();
                    send_rtp_to_udp(track_clone, audio_addr).await;
                }
                RTPCodecType::Video => {
                    // 视频轨道
                    write_to_sdp_file(codec_type::Video, sdp).unwrap();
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
enum codec_type {
    Audio,
    Video,
}
use crate::get_path::get_path;
use std::{fs::write, path::PathBuf};
fn write_to_sdp_file(codec_type: codec_type, sdp: String) -> Result<()> {
    let mut path:PathBuf = PathBuf::new();
    match codec_type {
        codec_type::Audio => {
            path = get_path().join("sdp").join("AudioSDP.sdp");
        }
        codec_type::Video => {
            path = get_path().join("sdp").join("VideoSDP.sdp");
        }
    };

    // 确保目录存在
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    write(path, sdp)?;
    return Ok(());
}