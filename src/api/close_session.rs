// 3.11 终止session（停止串流）
use reqwest::Client;
use crate::api::get_session_id;
use anyhow::{Result,anyhow};
use crate::api::get_stream_token::get_stream_token;
use tracing::{info, error, debug};
pub async fn close_session() -> Result<()>{
    info!("close_session: 开始终止串流会话");
    let client = Client::new();
    let session_id = get_session_id::get_session_id(None).await.unwrap();
    // 设置会话状态为关闭
    get_session_id::set_session_id_status(false);
    let url = format!("https://xhome.gssv-play-prod.xboxlive.com/v5/sessions/home/{}",session_id);
    debug!(session_id = %session_id, url = %url, "close_session: 发送 DELETE 请求");
    let stream_token = get_stream_token().await.unwrap();
    let Authorization = format!("Bearer {}", stream_token);
    let response = client.delete(url)
        .header("Authorization", Authorization)
        .header("Content-Type", "application/json")
        .send().await.unwrap();
    let response_code = response.status().as_u16();
    if (response_code < 200 || response_code > 299) {
        error!(code = response_code, "close_session: 终止会话失败");
        return Err(anyhow!("Failed to close session. Response code: {response_code}"));
    }
    info!("close_session: 会话已成功终止");
    return Ok(());
}