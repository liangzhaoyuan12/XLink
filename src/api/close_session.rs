use reqwest::Client;
use crate::api::get_session_id;
use anyhow::{Result,anyhow};
pub async fn close_session() -> Result<()>{
    let client = Client::new();
    let session_id = get_session_id::get_session_id(None).await.unwrap();
    // 设置会话状态为关闭
    get_session_id::set_session_id_status(false);
    let url = format!("https://uks.core.gssv-play-prodxhome.xboxlive.com/v5/sessions/home/{}",session_id);
    let response = client.delete(url).send().await.unwrap();
    let response_code = response.status().as_u16();
    if (response_code < 200 || response_code > 299) {
        return Err(anyhow!("Failed to close session. Response code: {response_code}"));
    }
    return Ok(());
}