use crate::web_rtc::close::close;
use crate::web_rtc::init::init;


pub async fn stream_start() {
    if let Err(e) = init().await {
        tracing::error!(error = %e, "failed to init WebRTC");
    }
}
pub async fn stream_stop() {
    close().await;
}