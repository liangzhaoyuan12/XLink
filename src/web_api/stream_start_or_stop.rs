use crate::web_rtc::close::close;
use crate::web_rtc::init::init;
use axum::http::StatusCode;
use tracing;


pub async fn stream_start() -> StatusCode {
    tokio::spawn(async move {
        if let Err(e) = init().await {
            tracing::error!(error = %e, "failed to init WebRTC");
        }
    });
    StatusCode::ACCEPTED
}
pub async fn stream_stop() {
    close().await;
}
