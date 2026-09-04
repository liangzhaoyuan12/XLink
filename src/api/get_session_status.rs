// 3.2 轮询状态
use reqwest::Client;
use crate::api::get_stream_token::get_stream_token;
use crate::api::get_session_id::get_session_id;
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use tracing::{info, debug, error};
use tokio::time::{sleep, Duration};

#[derive(Serialize, Deserialize, Debug)]
struct response {
    state: String,
}

pub async fn get_session_status() -> Result<()> {
    info!("get_session_status: entering");
    let client = Client::new();
    let session_id = get_session_id(None).await.unwrap();
    let url = format!("https://uks.core.gssv-play-prodxhome.xboxlive.com/v5/sessions/home/{}/state",session_id);
    let Authorization = format!("Bearer {}",get_stream_token().await.unwrap());

    loop {
        let response = client.get(&url)
        .header("Content-Type", "application/json")
        .header("Authorization", &Authorization)
        .send().await.unwrap();
        let response_code = response.status().as_u16();
        let response_text = response.text().await.unwrap();

        match  response_code{
            200 => {
                let response: response = serde_json::from_str(&response_text).unwrap();
                if(response.state == "Provisioned"){
                    info!(state = %response.state, "会话已就绪 (Provisioned)");
                    return Ok(());
                } else if response.state == "Failed" {
                    info!(state = %response.state, "会话 provision 失败");
                    return Err(anyhow!("the session failed to provision"));
                }
                else {
                    // 等待两秒后继续轮询
                    sleep(Duration::from_secs(2)).await;
                    debug!(state = %response.state, "会话尚未就绪, 重试中...");
                }
            }
            _ => {
                error!(response_code, "get_session_status: failed to get session status");
                return Err(anyhow!("failed to get session status, code: {response_code}"));
            }
        }
    }

}