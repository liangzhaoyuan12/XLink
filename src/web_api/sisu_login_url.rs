use axum::Json;
use serde::{Deserialize, Serialize};
use crate::api::get_sisu::get_sisu_redirect_url;
use crate::db::db_insert::db_insert;

#[derive(Debug, Serialize, Deserialize)]
pub struct SisuLoginUrl {
    url: String,
}

pub async fn get_sisu_login_url() ->Json<SisuLoginUrl> {
    let url = get_sisu_redirect_url().await.unwrap_or_else(|e| {
        tracing::error!(error = %e, "failed to get sisu redirect url");
        String::new()
    });
    return Json(SisuLoginUrl { url });
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SisuCodeAndState {
    code: String,
    state: String,
}

pub async fn set_sisu_code_and_state(Json(payload): Json<SisuCodeAndState>) {
    let code = payload.code;
    let state = payload.state;
    if let Err(e) = db_insert("sisu_code", &code).await {
        tracing::error!(error = %e, "failed to insert sisu_code");
    }
    if let Err(e) = db_insert("sisu_state", &state).await {
        tracing::error!(error = %e, "failed to insert sisu_state");
    }
}