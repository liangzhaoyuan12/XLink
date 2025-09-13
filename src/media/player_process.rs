// 控制ffplay进程, 播放sdp文件, 以及关闭进程
use tokio::process::{Command, Child};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use anyhow::Result;
use once_cell::sync::Lazy;
use crate::get_path::get_path;
use super::*;

static AUDIO_SDP_PATH: Lazy<PathBuf> = Lazy::new(|| {
    get_path().join("sdp").join("AudioSDP.sdp")
});
static VIDEO_SDP_PATH: Lazy<PathBuf> = Lazy::new(|| {
    get_path().join("sdp").join("VideoSDP.sdp")
});

#[derive(Clone)]
pub struct PlayerManager {
    processes: Arc<Mutex<HashMap<String, Child>>>,
}

impl PlayerManager {
    pub fn new() -> Self {
        PlayerManager {
            processes: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn play_sdp(&self, media_type: MediaType) -> Result<()> {
        let mut path_str = String::new();
        // 用于控制视频全屏和音频无窗口播放
        let mut command = String::new();
        match media_type {
            MediaType::Video => {
                path_str = VIDEO_SDP_PATH.to_str().unwrap().to_string();
                command = "-fs".to_string();
            }
            MediaType::Audio => {
                path_str = AUDIO_SDP_PATH.to_str().unwrap().to_string();
                command = "-nodisp".to_string();
            }
        }

        let mut child = Command::new("ffplay")
            .args([
                "-protocol_whitelist", "file,udp,rtp",
                "-i", &path_str, &command,
            ])
            .spawn()?; // 非阻塞启动

        let mut map = self.processes.lock().unwrap();
        map.insert(path_str, child);
        Ok(())
    }

    pub async fn stop_sdp<P: AsRef<Path>>(&self, sdp_path: P) -> tokio::io::Result<()> {
        let path_str = sdp_path.as_ref().to_string_lossy().to_string();

        let mut map = self.processes.lock().unwrap();
        if let Some(mut child) = map.remove(&path_str) {
            child.kill().await?; // 异步关闭
            println!("已关闭进程：{}", path_str);
        } else {
            println!("未找到对应进程：{}", path_str);
        }
        Ok(())
    }

    pub async fn stop_all(&self) {
        let mut map = self.processes.lock().unwrap();
        for (path, mut child) in map.drain() {
            let _ = child.kill().await;
            println!("已关闭：{}", path);
        }
    }
}
