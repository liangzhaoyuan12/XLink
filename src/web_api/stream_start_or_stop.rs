use crate::web_rtc::close::close;
use crate::web_rtc::init::init;


pub async fn stream_start() {
    init().await.unwrap();
}
pub async fn stream_stop() {
    close().await;
}