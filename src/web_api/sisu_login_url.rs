use axum::Json;
use serde::{Deserialize, Serialize};
use tracing::{info, debug};
use crate::api::get_sisu::get_sisu_redirect_url;
use crate::db::db_insert::db_insert;

#[derive(Debug, Serialize, Deserialize)]
pub struct SisuLoginUrl {
    url: String,
}

/// 将微软 SISU 登录 URL 中的 redirect_uri 替换为本地回调地址
/// 这样用户登录完成后，微软会自动跳转回 localhost，无需用户手动复制 URL
fn replace_redirect_uri(url: &str) -> String {
    let original_redirect = "ms-xal-000000004c20a908%3A%2F%2Fauth";
    let local_redirect = "http%3A%2F%2Flocalhost%3A3200%2Fapi%2Fauth-callback";

    if url.contains(original_redirect) {
        let replaced = url.replace(original_redirect, local_redirect);
        debug!("replace_redirect_uri: 已将 redirect_uri 替换为本地回调地址");
        replaced
    } else {
        debug!("replace_redirect_uri: URL 中未找到原始 redirect_uri，返回原 URL");
        url.to_string()
    }
}

pub async fn get_sisu_login_url() -> Json<SisuLoginUrl> {
    info!("get_sisu_login_url: 开始获取 SISU 登录 URL");
    let raw_url = get_sisu_redirect_url().await.unwrap();
    let url = replace_redirect_uri(&raw_url);
    info!(url = %url, "get_sisu_login_url: 返回登录 URL（已替换为本地回调）");
    Json(SisuLoginUrl { url })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SisuCodeAndState {
    code: String,
    state: String,
}

pub async fn set_sisu_code_and_state(Json(payload): Json<SisuCodeAndState>) {
    info!(code = %payload.code, state = %payload.state, "set_sisu_code_and_state: 保存登录凭证");
    db_insert("sisu_code", &payload.code).await.unwrap();
    db_insert("sisu_state", &payload.state).await.unwrap();
}
