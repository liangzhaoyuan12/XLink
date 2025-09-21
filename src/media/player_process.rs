use std::process::{Command, Child};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use anyhow::Result;
use once_cell::sync::Lazy;
use crate::get_path::get_path;
use super::MediaType;
use std::vec::Vec;
use crate::GLOBAL_RUNTIME;
use super::volume::get_volume;
use std::process::Stdio;

static AUDIO_SDP_PATH: Lazy<PathBuf> = Lazy::new(|| {
    get_path().join("sdp").join("AudioSDP.sdp")
});
static VIDEO_SDP_PATH: Lazy<PathBuf> = Lazy::new(|| {
    get_path().join("sdp").join("VideoSDP.sdp")
});

#[derive(Clone)]
pub struct PlayerManager {
    processes: Arc<Mutex<Vec<Child>>>, // 存储所有播放进程
}

impl PlayerManager {
    pub fn new() -> Self {
        PlayerManager {
            processes: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn play_sdp(&self, media_type: MediaType) -> Result<()> {
        let mut path_str = String::new();
        let mut ffmpeg_args: Vec<&str> = Vec::new();
        let mut ffplay_args: Vec<&str> = Vec::new();
        let mut volume = String::new();

        // FFmpeg 解码配置
        ffmpeg_args.push("-hwaccel");
        ffmpeg_args.push("auto");
        ffmpeg_args.push("-protocol_whitelist");
        ffmpeg_args.push("file,udp,rtp");
        ffmpeg_args.push("-i");

        match media_type {
            MediaType::Video => {
                path_str = VIDEO_SDP_PATH.to_str().unwrap().to_string();
                ffmpeg_args.push(&path_str);
                ffmpeg_args.push("-f");
                ffmpeg_args.push("nut");
                ffmpeg_args.push("-");

                // FFplay 播放配置（视频）
                ffplay_args.push("-f");
                ffplay_args.push("nut");
                ffplay_args.push("-fs"); // 全屏
                ffplay_args.push("-");
            }
            MediaType::Audio => {
                path_str = AUDIO_SDP_PATH.to_str().unwrap().to_string();
                ffmpeg_args.push(&path_str);
                ffmpeg_args.push("-f");
                ffmpeg_args.push("nut");
                ffmpeg_args.push("-");

                // FFplay 播放配置（音频）
                ffplay_args.push("-f");
                ffplay_args.push("nut");
                ffplay_args.push("-nodisp");
                volume = get_volume().await.to_string();
                ffplay_args.push("-volume");
                ffplay_args.push(&volume);
                ffplay_args.push("-");
            }
        }

        // 启动 FFmpeg 解码进程
        let mut ffmpeg_child = Command::new("ffmpeg")
            .args(ffmpeg_args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null()) // 不显示日志
            .spawn()?; // 非阻塞启动

        let ffmpeg_stdout = ffmpeg_child.stdout.take().unwrap();

        // 启动 FFplay 播放进程
        let mut ffplay_child = Command::new("ffplay")
            .args(ffplay_args)
            .stdin(ffmpeg_stdout)
            .stdout(Stdio::null()) // 不显示日志
            .stderr(Stdio::null()) // 不显示日志
            .spawn()?; // 非阻塞启动

        // 保存子进程句柄
        let mut list = self.processes.lock().unwrap();
        list.push(ffplay_child);
        list.push(ffmpeg_child);

        Ok(())
    }

    pub async fn stop_all(&self) {
        let mut list = self.processes.lock().unwrap();
        for child in &mut *list {
            let _ = child.kill();
        }
    }
}
