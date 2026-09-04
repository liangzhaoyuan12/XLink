// 设置音频和视频的码率
// 单位：kbps
use crate::db::{db_insert::db_insert, db_select::db_select};
use tracing::debug;
pub async fn set_video_code_rate(code_rate: u32) {
    debug!(code_rate, "设置视频码率");
    db_insert("video_code_rate", code_rate.to_string().as_str()).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save video_code_rate"));
}
pub async fn get_video_code_rate() -> u32{
    if let Ok(code_rate) = db_select("video_code_rate").await {
        return code_rate.value.parse::<u32>().unwrap_or_else(|e| {
            tracing::error!(error = %e, "Failed to parse video_code_rate");
            20 * 1024
        });
    } else {
        // 默认20Mbps
        return 20*1024;
    }
}
pub async fn set_audio_code_rate(code_rate: u32) {
    debug!(code_rate, "设置音频码率");
    db_insert("audio_code_rate", code_rate.to_string().as_str()).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save audio_code_rate"));
}
pub async fn get_audio_code_rate() -> u32{
    if let Ok(code_rate) = db_select("audio_code_rate").await {
        return code_rate.value.parse::<u32>().unwrap_or_else(|e| {
            tracing::error!(error = %e, "Failed to parse audio_code_rate");
            64
        });
    } else {
        // 默认64kbps
        return 64;
    }
}