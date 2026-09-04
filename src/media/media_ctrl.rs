use crate::get_path::get_path;
use super::player_process::PlayerManager;
use once_cell::sync::Lazy;
use crate::db::{db_insert::db_insert, db_select::db_select};
use super::MediaType;
use super::AUDIO_AVAILABLE_DEFAULT;
use super::VIDEO_AVAILABLE_DEFAULT;
use tracing::{info, debug};

static PLAYER_MANAGER: Lazy<PlayerManager> = Lazy::new(PlayerManager::new);

pub async fn play() {
    info!("play 入口");
    // let path = get_path();
    if(get_video_available().await) {
        info!("play 启动视频播放");
        PLAYER_MANAGER.play_sdp(MediaType::Video).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to start video player"));
    }
    if(get_audio_available().await) {
        info!("play 启动音频播放");
        PLAYER_MANAGER.play_sdp(MediaType::Audio).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to start audio player"));
    }
}
pub async fn stop() {
    info!("stop 入口");
    PLAYER_MANAGER.stop_all().await;
}

pub async fn set_video_available(available: bool) {
    info!(available, "set_video_available 入口");
    db_insert("video_available", available.to_string().as_str()).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save video_available"));
}

pub async fn set_audio_available(available: bool) {
    info!(available, "set_audio_available 入口");
    db_insert("audio_available", available.to_string().as_str()).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save audio_available"));

}

pub async fn get_video_available() -> bool {
    debug!("get_video_available 入口");
    if let Ok(value) = db_select("video_available").await {
        let available = value.value.parse::<bool>().unwrap_or(false);
        return available;
    } else {
        return VIDEO_AVAILABLE_DEFAULT;
    }
}

pub async fn get_audio_available() -> bool {
    debug!("get_audio_available 入口");
    if let Ok(value) = db_select("audio_available").await {
        let available = value.value.parse::<bool>().unwrap_or(false);
        return available;
    } else {
        return AUDIO_AVAILABLE_DEFAULT;
    }
}