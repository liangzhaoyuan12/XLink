// 分离音频和视频, 并且分别发送到不同端口
// 并且生成可供给fplay使用的sdp文件
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::rtp_transceiver::rtp_codec::RTPCodecType;
use super::send_rtp_to_udp::send_rtp_to_udp;
use crate::media::sdp::generate_sdp;
use anyhow::Result;
use crate::web_rtc::audio_addr;
use crate::web_rtc::video_addr;
use once_cell::sync::Lazy;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use tokio::sync::Notify;

pub static AUDIO_TRACK_STATUS: Lazy<Arc<AtomicBool>> = Lazy::new(|| Arc::new(AtomicBool::new(false)));
pub static VIDEO_TRACK_STATUS: Lazy<Arc<AtomicBool>> = Lazy::new(|| Arc::new(AtomicBool::new(false)));
pub static TRACK_NOTIFY: Lazy<Arc<Notify>> = Lazy::new(|| Arc::new(Notify::new()));

pub async fn check_tracks_status() {
    info!("check_tracks_status");
    // 创建 notified future 在循环之前，避免丢失通知
    let mut notified = Box::pin(TRACK_NOTIFY.notified());
    loop {
        if AUDIO_TRACK_STATUS.load(Ordering::SeqCst) && VIDEO_TRACK_STATUS.load(Ordering::SeqCst) {
            info!("音频和视频轨道均已准备好");
            break;
        }
        info!("等待音频和视频轨道准备好...");
        // 等待轨道就绪事件
        notified.as_mut().await;
        // 重新创建 notified future 以监听下一次通知
        notified = Box::pin(TRACK_NOTIFY.notified());
    };
}

pub async fn divide_audio_video(peer_connection: &RTCPeerConnection) {

    info!("进入divide_audio_video函数");
    peer_connection.on_track(Box::new(move |track, receiver, sender| {
        let kind = track.kind();
        let track_clone = track.clone();

        info!("进入on_track回调, 轨道类型: {:?}", kind);
        tokio::spawn(async move {
            info!("Track has started, of type: {:?}", kind);
            let codec = track_clone.codec();
            info!("🎧 收到 {:?} 轨道", kind);
            info!("📦 编码格式: {}", codec.capability.mime_type);
            let sdp = match generate_sdp(&codec.capability.mime_type, codec.payload_type) {
                Ok(s) => s,
                Err(e) => {
                    tracing::error!(error = %e, "failed to generate SDP for codec");
                    return;
                }
            };
            let sdp_fmtp = codec.capability.sdp_fmtp_line.clone();
            info!("sdp_fmtp: {:?}", sdp_fmtp);
            // 获取音频或视频的sps和pps, 防止解析错误
            let (mut sps, mut pps) = (Vec::new(), Vec::new());
            if let Some(sprop) = sdp_fmtp.split(';').find(|s| s.trim().starts_with("sprop-parameter-sets=")) {
                let sets = sprop.trim().trim_start_matches("sprop-parameter-sets=");
                let mut parts = sets.split(',');
                sps = parts.next().and_then(|s| STANDARD.decode(s).ok()).unwrap_or_default();
                pps = parts.next().and_then(|s| STANDARD.decode(s).ok()).unwrap_or_default();
            }            
            let payload_type = codec.payload_type;
            match kind {
                RTPCodecType::Audio => {
                    // 音频轨道
                    // 设置音频轨道状态为true
                    AUDIO_TRACK_STATUS.store(true, Ordering::SeqCst);
                    // 通知等待者音频轨道已就绪
                    TRACK_NOTIFY.notify_waiters();
                    write_to_sdp_file(codec_type::Audio, sdp).unwrap_or_else(|e| {
                        tracing::error!(error = %e, "failed to write audio SDP file");
                    });
                    send_rtp_to_udp(track_clone, audio_addr, payload_type, false).await;
                }
                RTPCodecType::Video => {
                    // 视频轨道
                    // 设置视频轨道状态为true
                    VIDEO_TRACK_STATUS.store(true, Ordering::SeqCst);
                    // 通知等待者视频轨道已就绪
                    TRACK_NOTIFY.notify_waiters();
                    write_to_sdp_file(codec_type::Video, sdp).unwrap_or_else(|e| {
                        tracing::error!(error = %e, "failed to write video SDP file");
                    });
                    send_rtp_to_udp(track_clone, video_addr, payload_type, true).await;
                }
                _ => {
                    // 未指定
                    info!("不支持的轨道类型: {:?}", kind);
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
use tracing::info;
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
        std::fs::create_dir_all(parent).expect("failed to create SDP directory");
    }

    write(path, sdp).map_err(|e| anyhow::anyhow!("failed to write SDP file: {}", e))?;
    return Ok(());
}