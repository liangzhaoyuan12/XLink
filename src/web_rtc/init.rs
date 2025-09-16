use webrtc::peer_connection::RTCPeerConnection;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::api::APIBuilder;
use webrtc::rtp_transceiver::{RTCRtpTransceiverInit, rtp_codec::RTPCodecType, rtp_transceiver_direction::RTCRtpTransceiverDirection};
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::data_channel::data_channel_init::RTCDataChannelInit;
use webrtc::api::media_engine::MediaEngine;
use crate::api::send_sdp::send_sdp;
use crate::web_rtc::divide_audio_video::divide_audio_video;
use tokio::time::{sleep, Duration};
use crate::api::get_sdp::get_sdp;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use anyhow::{anyhow, Result};
use webrtc::peer_connection::sdp::sdp_type::RTCSdpType;
use webrtc::ice_transport::ice_candidate::RTCIceCandidate;
use std::sync::{Arc};
use tokio::sync::Mutex;
use crate::api::send_ice::send_ice;
use crate::api::get_session_status::get_session_status;
use crate::api::get_ice::get_ice;
use super::*;
use super::turn::TurnServerConfig;
use crate::media::media_ctrl;
use super::channel::{message_channel::message_channel_init, control_channel::control_channel_init, input_channel::input_channel_init, chat_channel};
use once_cell::sync::Lazy;

pub static PEER_CONNECTION: Lazy<Arc<Mutex<Option<RTCPeerConnection>>>> = Lazy::new(|| {
    Arc::new(Mutex::new(None))
});

pub async fn init() -> Result<()> {
    // 等待主机就绪
    get_session_status().await.unwrap();

    // 设置stun和turn服务器(turn服务器暂未实现)
    let mut ice_servers = Vec::<RTCIceServer>::new();
    ice_servers = [
        RTCIceServer {
            urls: vec!["stun:stun.l.google.com:19302".to_string()],
            ..Default::default()
        },
        RTCIceServer {
            urls: vec!["stun:stun.services.mozilla.com:3478".to_string()],
            ..Default::default()
        },
        RTCIceServer {
            urls: vec!["stun.miwifi.com:3478".to_string()],
            ..Default::default()
        },
        RTCIceServer {
            urls: vec!["stun.chat.bilibili.com:3478".to_string()],
            ..Default::default()
        },
        RTCIceServer {
            urls: vec!["stun.cloudflare.com:3478".to_string()],
            ..Default::default()
        },
        RTCIceServer {
            urls: vec!["stun.qq.com:3478".to_string()],
            ..Default::default()
        },
        RTCIceServer {
            urls: vec!["turn.cloudflare.com:3478".to_string()],
            ..Default::default()
        },
        RTCIceServer {
            urls: vec!["stun.nextcloud.com:3478".to_string()],
            ..Default::default()
        }
    ].to_vec();
    // 若有turn服务器配置，则添加turn服务器
    if let Some(turn_server) = TurnServerConfig::get().await {
        ice_servers.push(
            RTCIceServer {
                urls: vec![turn_server.server],
                username: turn_server.username,
                credential: turn_server.password,
            }
        );
    }


    // 设置默认的支持的解码器
    let mut media_engine = MediaEngine::default();
    media_engine.register_default_codecs().unwrap();

    let peer_config = RTCConfiguration{
        ice_servers: ice_servers,
        ..Default::default()
    };

    let api = APIBuilder::new()
        .with_media_engine(media_engine)
        .build();

    let peer_connection = api.new_peer_connection(peer_config).await.unwrap();


    // 音频只接收
    peer_connection.add_transceiver_from_kind(RTPCodecType::Audio, Some(RTCRtpTransceiverInit{
        direction: RTCRtpTransceiverDirection::Recvonly,
        send_encodings: vec![],
    })).await.unwrap();

    // 视频只接收
    peer_connection.add_transceiver_from_kind(RTPCodecType::Video, Some(RTCRtpTransceiverInit{
        direction: RTCRtpTransceiverDirection::Recvonly,
        send_encodings: vec![],
    })).await.unwrap();

    // 设置4个数据通道
    let channel_config = RTCDataChannelInit {
        ordered: Some(true),
        protocol: Some("1.0".to_string()),
        ..Default::default()
    };
    let input_channel = peer_connection.create_data_channel("input", Some(channel_config)).await.unwrap();
    let mut channel_config = RTCDataChannelInit {
        protocol: Some("chatV1".to_string()),
        ..Default::default()
    };
    let chat_channel = peer_connection.create_data_channel("chat", Some(channel_config.clone())).await.unwrap();
    channel_config.protocol = Some("controlV1".to_string());
    let control_channel = peer_connection.create_data_channel("control", Some(channel_config.clone())).await.unwrap();
    channel_config.protocol = Some("messageV1".to_string());
    let message_channel = peer_connection.create_data_channel("message", Some(channel_config)).await.unwrap();

    // 设置本地的sdp
    let sdp_offer = peer_connection.create_offer(None).await.unwrap();
    let mut sdp_str = sdp_offer.sdp;

    if !sdp_str.contains("b=AS:") {
        // 插入视频码率限制（默认20Mbps）
        if let Some(pos) = sdp_str.find("m=video") {
            let insert_pos = pos;
            let code = format!("b=AS:{}\r\n",code_rate::get_video_code_rate().await);
            sdp_str.insert_str(insert_pos, &code);
        }
        // 插入音频码率限制（默认64kbps）
        if let Some(pos) = sdp_str.find("m=audio") {
            let insert_pos = pos;
            let code = format!("b=AS:{}\r\n",code_rate::get_audio_code_rate().await);
            sdp_str.insert_str(insert_pos, &code);
        }
    }else {
        // 对应如果已经存在b=AS:，则替换视频码率限制
        // 替换视频码率限制
        if let Some(video_pos) = sdp_str.find("m=video") {
            if let Some(b_pos) = sdp_str[video_pos..].find("b=AS:") {
                let start = video_pos + b_pos;
                if let Some(end) = sdp_str[start..].find("\r\n") {
                    let end_pos = start + end + 2;
                    let new_code = format!("b=AS:{}\r\n", code_rate::get_video_code_rate().await);
                    sdp_str.replace_range(start..end_pos, &new_code);
                }
            }
        }

        // 替换音频码率限制
        if let Some(audio_pos) = sdp_str.find("m=audio") {
            if let Some(b_pos) = sdp_str[audio_pos..].find("b=AS:") {
                let start = audio_pos + b_pos;
                if let Some(end) = sdp_str[start..].find("\r\n") {
                    let end_pos = start + end + 2;
                    let new_code = format!("b=AS:{}\r\n", code_rate::get_audio_code_rate().await);
                    sdp_str.replace_range(start..end_pos, &new_code);
                }
            }
        }
    }
    let sdp_offer = RTCSessionDescription::offer(sdp_str.clone()).unwrap();
    peer_connection.set_local_description(sdp_offer.clone()).await.unwrap();

    
    send_sdp(sdp_str).await.unwrap();

    // 等待两秒, 为了确保服务器已经收到SDP
    sleep(Duration::from_secs(2)).await;
    let mut remote_sdp = String::new();
    // 最大尝试次数10
    let max_time:u8 = 10;
    let mut count:u8 = 0;
    loop {
        if let Ok(sdp) = get_sdp().await {
            remote_sdp = sdp;
            break;
        } else {
            // 等待500毫秒, 再次尝试获取SDP
            sleep(Duration::from_millis(500)).await;
            count += 1;
            if(count >= max_time) {
                return Err(anyhow!("Failed to get SDP from server"));
            }
        }
    }
    
    let remote_description = RTCSessionDescription::answer(remote_sdp).unwrap();
    peer_connection.set_remote_description(remote_description).await.unwrap();

    // 监听ice_candidate事件
    // 查看本地可用的IP和端口
    let ice_candidates = Arc::new(Mutex::new(Vec::<RTCIceCandidate>::new()));
    let candidates_clone = Arc::clone(&ice_candidates);
    peer_connection.on_ice_candidate(Box::new(move |candidate: Option<RTCIceCandidate>| {
        let candidates_clone = candidates_clone.clone();
        Box::pin(async move{
            if let Some(c) = candidate {
                println!("ICE 候选发现: {:?}", c);
                let mut cache = candidates_clone.lock().await;
                cache.push(c.clone());
            }
        })
    }));

    // 发送ice_candidate
    // 发送本地可用的IP和端口
    send_ice(ice_candidates.lock().await.clone()).await.unwrap();

    // 设置远程ICECandidates
    get_ice(&peer_connection).await.unwrap();

    // 阻塞在检查状态上
    check_status::check_status(&peer_connection).await;

    // 并发进行初始化
    tokio::join!(
        // 4个通道(chat通道没用到)
        control_channel_init(control_channel), 
        message_channel_init(message_channel),
        input_channel_init(input_channel),

        // 分离音频和视频, 并将音频和视频发送到指定的IP和端口
        // 生成sdp文件
        divide_audio_video(&peer_connection)
    );

    // divide_audio_video(&peer_connection).await;

    // 播放
    media_ctrl::play().await;

    // 将连接设置为静态
    // 方便对连接进行释放
    let mut global_peer_conn = PEER_CONNECTION.lock().await;
    *global_peer_conn = Some(peer_connection);

    unimplemented!();
}