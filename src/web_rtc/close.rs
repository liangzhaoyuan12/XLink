use crate::api::close_session::close_session;
use crate::media::media_ctrl::stop;
use super::channel::message_channel::IS_ACK;
use super::init::PEER_CONNECTION;

pub async fn close() {
    // 结束会话, 通过信令通知主机
    close_session().await.unwrap();
    // 结束ffplay和ffmpeg进程
    stop().await;
    // 将message通道的ACK标志位设置为false
    unsafe { IS_ACK = false; }
    // 关闭peerConnection
    if let Some(peer_conn) = PEER_CONNECTION.lock().await.take() {
        peer_conn.close().await.unwrap();
    }
}