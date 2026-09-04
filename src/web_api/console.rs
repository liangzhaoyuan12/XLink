use axum::Json;
use serde::{Deserialize, Serialize};
use tracing::info;
use crate::api::get_console::{get_console, Console};
use crate::db::db_insert::db_insert;

#[derive(Serialize, Deserialize, Debug)]
pub struct ConsoleList {
    pub consoles: Option<Vec<Console>>,
}
pub async fn _get_console() -> Json<ConsoleList> {
    info!("_get_console 入口");
    if let Ok(consoles) = get_console().await {
        info!(count = consoles.len(), "_get_console 获取主机列表成功");
        let json = ConsoleList {
            consoles: Some(consoles),
        };
        return Json(json);
    } else {
        info!("_get_console 获取主机列表失败, 返回空列表");
        let json = ConsoleList {
            consoles: None,
        };
        return Json(json);
    }
}
pub async fn _save_console(Json(payload): Json<Console>) {
    info!(id = %payload.id, "_save_console 入口");
    db_insert("host_id", &payload.id).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save host_id"));
}