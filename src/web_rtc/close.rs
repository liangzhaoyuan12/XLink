use crate::api::close_session::close_session;
use crate::media::media_ctrl::stop;
use super::channel::message_channel::IS_ACK;
use super::init::PEER_CONNECTION;
use super::divide_audio_video::{AUDIO_TRACK_STATUS, VIDEO_TRACK_STATUS};
use std::sync::atomic::Ordering;
use super::channel::{input_channel::INPUT_CHANNEL_STATUS, control_channel::CONTROL_CHANNEL_STATUS};
use super::send_rtp_to_udp::STATUS as RTP_STATUS;
// 用于检测xbox端是否主动断开连接, 如果断开连接则关闭所有进程
use super::check_status::PEER_CONNECTION_STATUS;
use tracing::info;

pub async fn close() {
    // 结束会话, 通过信令通知主机
    close_session().await.unwrap_or(());
    // 结束ffplay和ffmpeg进程
    stop().await;
    // 将message通道的ACK标志位设置为false
    IS_ACK.store(false, Ordering::SeqCst);

    // 关闭peerConnection
    if let Some(peer_conn) = PEER_CONNECTION.lock().await.take() {
        peer_conn.close().await.unwrap_or_else(|e| {
            tracing::error!(error = %e, "failed to close peer connection");
        });
    }
    let (audio_track_status, video_track_status) = (AUDIO_TRACK_STATUS.clone(), VIDEO_TRACK_STATUS.clone());
    audio_track_status.store(false, Ordering::SeqCst);
    video_track_status.store(false, Ordering::SeqCst);

    let (input_channel_status, control_channel_status) = (INPUT_CHANNEL_STATUS.clone(), CONTROL_CHANNEL_STATUS.clone());
    input_channel_status.store(false, Ordering::SeqCst);
    control_channel_status.store(false, Ordering::SeqCst);

    RTP_STATUS.store(false, Ordering::SeqCst);
    info!("Session closed.");
}

// 检测到xbox端断开连接时调用
pub async fn close_by_xbox_init() {
    tokio::spawn(async {
        let mut disconnected_since: Option<std::time::Instant> = None;
        loop {
                if !PEER_CONNECTION_STATUS.load(Ordering::SeqCst) {
                    match disconnected_since {
                        None => {
                            // 首次检测到断开，记录时间
                            disconnected_since = Some(std::time::Instant::now());
                            info!("检测到连接断开，等待10秒观察是否恢复...");
                        }
                        Some(since) => {
                            // 已经断开超过10秒，确认关闭
                            if since.elapsed() > std::time::Duration::from_secs(10) {
                                info!("连接断开超过10秒，关闭会话");
                                PEER_CONNECTION_STATUS.store(true, Ordering::SeqCst);
                                disconnected_since = None;
                                close().await;
                            }
                        }
                    }
                } else {
                    // 连接正常，重置断开计时
                    disconnected_since = None;
                }
                tokio::time::sleep(std::time::Duration::from_secs(2)).await
        }
    });
}
