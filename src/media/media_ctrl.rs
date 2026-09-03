use crate::get_path::get_path;
use super::player_process::PlayerManager;
use once_cell::sync::Lazy;
use crate::db::{db_insert::db_insert, db_select::db_select};
use super::MediaType;
use super::AUDIO_AVAILABLE_DEFAULT;
use super::VIDEO_AVAILABLE_DEFAULT;

static PLAYER_MANAGER: Lazy<PlayerManager> = Lazy::new(PlayerManager::new);

pub async fn play() {
    // let path = get_path();
    if(get_video_available().await) {
        if let Err(e) = PLAYER_MANAGER.play_sdp(MediaType::Video).await {
            tracing::error!(error = %e, "failed to play video SDP");
        }
    }
    if(get_audio_available().await) {
        if let Err(e) = PLAYER_MANAGER.play_sdp(MediaType::Audio).await {
            tracing::error!(error = %e, "failed to play audio SDP");
        }
    }
}
pub async fn stop() {
    PLAYER_MANAGER.stop_all().await;
}

pub async fn set_video_available(available: bool) {
    if let Err(e) = db_insert("video_available", available.to_string().as_str()).await {
        tracing::error!(error = %e, "failed to set video available");
    }
}

pub async fn set_audio_available(available: bool) {
    if let Err(e) = db_insert("audio_available", available.to_string().as_str()).await {
        tracing::error!(error = %e, "failed to set audio available");
    }
}

pub async fn get_video_available() -> bool {
    if let Ok(value) = db_select("video_available").await {
        return value.value.parse::<bool>().unwrap_or_else(|e| {
            tracing::error!(error = %e, "failed to parse video available");
            VIDEO_AVAILABLE_DEFAULT
        });
    } else {
        return VIDEO_AVAILABLE_DEFAULT;
    }
}

pub async fn get_audio_available() -> bool {
    if let Ok(value) = db_select("audio_available").await {
        return value.value.parse::<bool>().unwrap_or_else(|e| {
            tracing::error!(error = %e, "failed to parse audio available");
            AUDIO_AVAILABLE_DEFAULT
        });
    } else {
        return AUDIO_AVAILABLE_DEFAULT;
    }
}