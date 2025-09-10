use reqwest::Client;
use crate::api::get_session_id;
pub async fn close_session() {
    let client = Client::new();
    let session_id = get_session_id::get_session_id(None).await.unwrap();
    // 设置会话状态为关闭
    get_session_id::set_session_id_status(false);
    let url = format!("https://uks.core.gssv-play-prodxhome.xboxlive.com/v5/sessions/home/{}",session_id);
    client.delete(url).send().await.unwrap();
}