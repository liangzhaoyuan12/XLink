use anyhow::{Result, anyhow};
use webrtc::rtp_transceiver::rtp_codec::RTCRtpCodecParameters;
use webrtc::api::media_engine::*;
use webrtc::rtp_transceiver::rtp_codec::{RTCRtpCodecCapability, RTPCodecType};
use webrtc::peer_connection::RTCPeerConnection;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::api::APIBuilder;
use webrtc::rtp_transceiver::{RTCRtpTransceiverInit, rtp_transceiver_direction::RTCRtpTransceiverDirection};
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::data_channel::data_channel_init::RTCDataChannelInit;
use webrtc::data_channel::RTCDataChannel;
use webrtc::api::media_engine::MediaEngine;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::ice_transport::ice_candidate::RTCIceCandidate;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration as TokioDuration};
use once_cell::sync::Lazy;
use tracing::info;

use crate::api::send_sdp::send_sdp;
use crate::api::get_sdp::get_sdp;
use crate::api::send_ice::send_ice;
use crate::api::get_ice::get_ice;
use crate::api::get_session_status::get_session_status;
use crate::web_rtc::divide_audio_video::divide_audio_video;
use crate::web_rtc::check_status;
use crate::web_rtc::divide_audio_video::check_tracks_status;
use crate::web_rtc::channel::input_channel::INPUT_CHANNEL_STATUS;
use crate::web_rtc::channel::control_channel::CONTROL_CHANNEL_STATUS;
use crate::web_rtc::channel::{message_channel::message_channel_init, control_channel::control_channel_init, input_channel::input_channel_init};
use crate::media::media_ctrl;
use crate::web_rtc::close::close_by_xbox_init;
use super::turn::TurnServerConfig;
use std::sync::atomic::Ordering;

pub static PEER_CONNECTION: Lazy<Arc<Mutex<Option<Arc<RTCPeerConnection>>>>> = Lazy::new(|| {
    Arc::new(Mutex::new(None))
});

/// 设置 ICE 服务器列表（STUN + TURN）
fn setup_ice_servers() -> Vec<RTCIceServer> {
    let mut servers = vec![
        RTCIceServer { urls: vec!["stun:stun.l.google.com:19302".into()], ..Default::default() },
        RTCIceServer { urls: vec!["stun:stun.services.mozilla.com:3478".into()], ..Default::default() },
        RTCIceServer { urls: vec!["stun:stun.miwifi.com:3478".into()], ..Default::default() },
        RTCIceServer { urls: vec!["stun:stun.chat.bilibili.com:3478".into()], ..Default::default() },
        RTCIceServer { urls: vec!["stun:stun.cloudflare.com:3478".into()], ..Default::default() },
        RTCIceServer { urls: vec!["stun:stun.qq.com:3478".into()], ..Default::default() },
        RTCIceServer { urls: vec!["stun:stun.nextcloud.com:3478".into()], ..Default::default() },
    ];
    servers
}

/// 异步获取 TURN 服务器配置并添加到 ICE 列表
async fn add_turn_server(ice_servers: &mut Vec<RTCIceServer>) {
    if let Some(turn) = TurnServerConfig::get().await {
        let url = if turn.server.starts_with("turn:") || turn.server.starts_with("turns:") {
            turn.server
        } else {
            format!("turn:{}", turn.server)
        };
        ice_servers.push(RTCIceServer {
            urls: vec![url],
            username: turn.username,
            credential: turn.password,
        });
    }
}

/// 设置媒体引擎（注册编解器）
fn setup_media_engine() -> Result<MediaEngine> {
    let mut engine = MediaEngine::default();

    // Opus 音频
    engine.register_codec(RTCRtpCodecParameters {
        capability: RTCRtpCodecCapability {
            mime_type: MIME_TYPE_OPUS.to_owned(),
            clock_rate: 48000,
            channels: 2,
            sdp_fmtp_line: "".to_owned(),
            rtcp_feedback: vec![],
        },
        payload_type: 111,
        ..Default::default()
    }, RTPCodecType::Audio)?;

    // H264 视频（三种 profile）
    for (profile, pt) in [("42e01f", 102), ("4d001f", 103), ("64001f", 104)] {
        engine.register_codec(RTCRtpCodecParameters {
            capability: RTCRtpCodecCapability {
                mime_type: MIME_TYPE_H264.to_owned(),
                clock_rate: 90000,
                channels: 0,
                sdp_fmtp_line: format!("profile-level-id={};level-asymmetry-allowed=1;packetization-mode=1", profile),
                rtcp_feedback: vec![],
            },
            payload_type: pt,
            ..Default::default()
        }, RTPCodecType::Video)?;
    }

    Ok(engine)
}

/// 创建 PeerConnection、收发器和数据通道
async fn setup_peer_connection(engine: MediaEngine, ice_servers: Vec<RTCIceServer>) -> Result<(Arc<RTCPeerConnection>, Arc<RTCDataChannel>, Arc<RTCDataChannel>, Arc<RTCDataChannel>, Arc<RTCDataChannel>)> {
    let config = RTCConfiguration { ice_servers, ..Default::default() };
    let api = APIBuilder::new().with_media_engine(engine).build();
    let pc = Arc::new(api.new_peer_connection(config).await?);

    // 分离音视频
    divide_audio_video(&pc).await;

    // 音频/视频只接收
    pc.add_transceiver_from_kind(RTPCodecType::Audio, Some(RTCRtpTransceiverInit {
        direction: RTCRtpTransceiverDirection::Recvonly,
        send_encodings: vec![],
    })).await?;
    pc.add_transceiver_from_kind(RTPCodecType::Video, Some(RTCRtpTransceiverInit {
        direction: RTCRtpTransceiverDirection::Recvonly,
        send_encodings: vec![],
    })).await?;

    // 数据通道
    let base_config = RTCDataChannelInit {
        ordered: Some(true),
        protocol: Some("1.0".to_string()),
        ..Default::default()
    };
    let input_ch = pc.create_data_channel("input", Some(base_config.clone())).await?;

    let mut chat_config = RTCDataChannelInit { protocol: Some("chatV1".into()), ..Default::default() };
    let chat_ch = pc.create_data_channel("chat", Some(chat_config.clone())).await?;

    chat_config.protocol = Some("controlV1".into());
    let control_ch = pc.create_data_channel("control", Some(chat_config.clone())).await?;

    chat_config.protocol = Some("messageV1".into());
    let message_ch = pc.create_data_channel("message", Some(chat_config)).await?;

    Ok((pc, input_ch, chat_ch, control_ch, message_ch))
}

/// SDP offer/answer 交换
async fn exchange_sdp(pc: &RTCPeerConnection) -> Result<()> {
    let offer = pc.create_offer(None).await?;
    let sdp_str = offer.sdp;

    pc.set_local_description(pc.create_offer(None).await?).await?;
    send_sdp(sdp_str).await?;
    info!("SDP sent to server");

    sleep(TokioDuration::from_secs(2)).await;

    // 轮询获取远端 SDP（最多 255 次，每次 500ms）
    let mut remote_sdp = String::new();
    for attempt in 0..u8::MAX {
        match get_sdp().await {
            Ok(sdp) => {
                remote_sdp = sdp;
                info!("Got remote SDP from server");
                break;
            }
            Err(_) => {
                sleep(TokioDuration::from_millis(500)).await;
                info!("Retrying to get remote SDP... attempt {}/255", attempt + 1);
                if attempt >= u8::MAX - 1 {
                    return Err(anyhow!("Failed to get SDP from server after 255 attempts"));
                }
            }
        }
    }

    let remote_desc = RTCSessionDescription::answer(remote_sdp)
        .map_err(|e| anyhow!("failed to create remote SDP answer: {}", e))?;
    pc.set_remote_description(remote_desc).await?;
    info!("SDP exchange completed");
    Ok(())
}

/// ICE candidate 交换
async fn exchange_ice(pc: &RTCPeerConnection) -> Result<()> {
    let candidates = Arc::new(Mutex::new(Vec::<RTCIceCandidate>::new()));
    let candidates_clone = Arc::clone(&candidates);

    pc.on_ice_candidate(Box::new(move |candidate: Option<RTCIceCandidate>| {
        let c = candidates_clone.clone();
        Box::pin(async move {
            if let Some(cand) = candidate {
                info!("ICE candidate: {:?}", cand);
                c.lock().await.push(cand.clone());
            }
        })
    }));

    send_ice(candidates.lock().await.clone()).await?;

    // 轮询获取远端 ICE（最多 255 次，每次 500ms）
    for _ in 0..u8::MAX {
        if get_ice(pc).await.is_ok() {
            break;
        }
        sleep(TokioDuration::from_millis(500)).await;
    }

    Ok(())
}

/// 主初始化入口
pub async fn init() -> Result<()> {
    // 1. 等待主机就绪
    get_session_status().await?;

    // 2. 设置 ICE 服务器
    let mut ice_servers = setup_ice_servers();
    add_turn_server(&mut ice_servers).await;

    // 3. 设置媒体引擎
    let engine = setup_media_engine()?;

    // 4. 创建 PeerConnection 和数据通道
    let (pc, input_ch, _chat_ch, control_ch, message_ch) = setup_peer_connection(engine, ice_servers).await?;

    // 5. SDP 交换
    exchange_sdp(&pc).await?;

    // 6. ICE 交换
    exchange_ice(&pc).await?;

    // 7. 检查连接状态
    check_status::check_status(&pc).await;

    INPUT_CHANNEL_STATUS.store(true, Ordering::SeqCst);
    CONTROL_CHANNEL_STATUS.store(true, Ordering::SeqCst);

    // 8. 并发初始化通道和媒体
    info!("并发进行初始化");
    tokio::join!(
        control_channel_init(control_ch),
        message_channel_init(message_ch),
        input_channel_init(input_ch),
        check_tracks_status()
    );
    info!("Channels and media division initialized");

    // 9. 播放
    media_ctrl::play().await;

    // 10. 保存连接
    *PEER_CONNECTION.lock().await = Some(pc.clone());

    // 11. 监听 Xbox 断开
    close_by_xbox_init().await;

    info!("WebRTC init finished");
    Ok(())
}
