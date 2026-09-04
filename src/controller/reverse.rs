use crate::db::{db_select::db_select, db_insert::db_insert};
use tracing::{info, debug};

pub async fn get_x_reverse() ->bool {
    debug!("get_x_reverse 入口");
    if let Ok(result) = db_select("x_reverse").await {
        return result.value.parse::<bool>().unwrap_or(false);
    } else {
        // 默认false
        return false;
    }
}
pub async fn get_y_reverse() ->bool {
    debug!("get_y_reverse 入口");
    if let Ok(result) = db_select("y_reverse").await {
        return result.value.parse::<bool>().unwrap_or(false);
    } else {
        // 默认false
        return false;
    }
}
pub async fn set_x_reverse(status: bool) {
    info!(status, "set_x_reverse 入口");
    db_insert("x_reverse", status.to_string().as_str()).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save x_reverse"));
}
pub async fn set_y_reverse(status: bool) {
    info!(status, "set_y_reverse 入口");
    db_insert("y_reverse", status.to_string().as_str()).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save y_reverse"));
}