use crate::db::{db_select::db_select, db_insert::db_insert};
use tracing::debug;

pub async fn get_off_line_time() ->u64 {
    if let Ok(result) = db_select("offline_time").await {
        return result.value.parse::<u64>().unwrap_or_else(|e| {
            tracing::error!(error = %e, "Failed to parse offline_time");
            20
        });
    } else {
        // 默认20分钟
        return 20;
    }
}
pub async fn set_off_line_time(time: u64) {
    debug!(minutes = time, "设置离线超时时间");
    db_insert("offline_time", time.to_string().as_str()).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save offline_time"));
}