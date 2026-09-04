use serde::{Deserialize, Serialize};
use crate::media::volume::{get_volume};
use crate::web_rtc::code_rate::{get_audio_code_rate, get_video_code_rate};
use crate::media::media_ctrl::{get_audio_available, get_video_available};
use crate::web_rtc::turn::TurnServerConfig;
use axum::Json;
use crate::controller::reverse::{get_x_reverse, get_y_reverse};
use crate::web_rtc::off_line_time::{get_off_line_time};
use crate::db::db_delete::db_delete_all;
use crate::db::db_insert::db_insert_batch;

#[derive(Serialize, Deserialize, Debug)]
pub struct Setting {
    Volume: u8, // 0-100
    // 单位kbps
    VideoCodeRate: u32,
    AudioCodeRate: u32,
    VideoAvailable: bool,
    AudioAvailable: bool,
    TurnServer: Option<TurnServer>,
    X_Axis_Reverse: bool,
    Y_Axis_Reverse: bool,
    // 单位分钟
    AutomaticOfflineTime: u64,
}


#[derive(Serialize, Deserialize, Debug, Default)]
struct TurnServer {
    Server: String,
    Username: String,
    Password: String,
}
pub async fn get_setting() -> Json<Setting> {
    // 并行查询所有设置项
    let (
        volume,
        video_code_rate,
        audio_code_rate,
        video_available,
        audio_available,
        x_reverse,
        y_reverse,
        off_line_time,
        turn_config,
    ) = tokio::join!(
        get_volume(),
        get_video_code_rate(),
        get_audio_code_rate(),
        get_video_available(),
        get_audio_available(),
        get_x_reverse(),
        get_y_reverse(),
        get_off_line_time(),
        TurnServerConfig::get(),
    );

    let turn_server = match turn_config {
        Some(config) => TurnServer {
            Server: config.server,
            Username: config.username,
            Password: config.password,
        },
        None => TurnServer::default(),
    };

    let setting = Setting {
        Volume: volume,
        VideoCodeRate: video_code_rate,
        AudioCodeRate: audio_code_rate,
        VideoAvailable: video_available,
        AudioAvailable: audio_available,
        TurnServer: Some(turn_server),
        X_Axis_Reverse: x_reverse,
        Y_Axis_Reverse: y_reverse,
        AutomaticOfflineTime: off_line_time,
    };
    return Json(setting);
}

pub async fn set_setting(Json(payload): Json<Setting>) {
    // 构建批量键值对，单事务写入
    let mut pairs: Vec<(&str, String)> = vec![
        ("volume", payload.Volume.to_string()),
        ("video_code_rate", payload.VideoCodeRate.to_string()),
        ("audio_code_rate", payload.AudioCodeRate.to_string()),
        ("video_available", payload.VideoAvailable.to_string()),
        ("audio_available", payload.AudioAvailable.to_string()),
        ("x_reverse", payload.X_Axis_Reverse.to_string()),
        ("y_reverse", payload.Y_Axis_Reverse.to_string()),
        ("offline_time", payload.AutomaticOfflineTime.to_string()),
    ];

    if let Some(turn) = &payload.TurnServer {
        pairs.push(("turn_server", turn.Server.clone()));
        pairs.push(("turn_username", turn.Username.clone()));
        pairs.push(("turn_password", turn.Password.clone()));
    }

    let borrowed_pairs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    if let Err(e) = db_insert_batch(&borrowed_pairs).await {
        tracing::error!(error = %e, "failed to batch insert settings");
    }
}

pub async fn logout() {
    if let Err(e) = db_delete_all().await {
        tracing::error!(error = %e, "failed to delete all db entries");
    }
}
