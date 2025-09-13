use crate::api::close_session::close_session;
use crate::media::media_ctrl::stop;
use super::channel::message_channel::IS_ACK;

pub async fn close() {
    close_session().await.unwrap();
    stop().await;
    unsafe { IS_ACK = false; }
    
}