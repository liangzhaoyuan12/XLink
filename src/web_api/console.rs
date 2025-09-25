use axum::Json;
use serde::{Deserialize, Serialize};
use crate::api::get_session_id::get_session_id;
use crate::api::get_console::{get_console, Console};

#[derive(Serialize, Deserialize, Debug)]
pub struct ConsoleList {
    pub consoles: Option<Vec<Console>>,
}
pub async fn _get_console() -> Json<ConsoleList> {
    if let Ok(consoles) = get_console().await {
        let json = ConsoleList {
            consoles: Some(consoles),
        };
        return Json(json);
    } else {
        let json = ConsoleList {
            consoles: None,
        };
        return Json(json);
    }
}
pub async fn _save_console(Json(payload): Json<Console>) {
    get_session_id(Some(payload.id)).await.unwrap();
}