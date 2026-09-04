use crate::web_rtc::close::close;
use crate::web_rtc::init::init;
use tracing::info;

pub async fn stream_start() {
    info!("stream_start: 开始串流");
    init().await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to initialize stream"));
    info!("stream_start: 串流初始化完成");
}
pub async fn stream_stop() {
    info!("stream_stop: 停止串流");
    close().await;
    info!("stream_stop: 串流已停止");
}