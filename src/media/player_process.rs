// 使用ffmpeg解码, 将数据通过管道输出, 使用ffplay播放
// 在ffmpeg中实现了硬件解码
// use tokio::process::{Command, Child};
use std::process::{Command, Child};
use std::path::{PathBuf};
use std::sync::{Arc, Mutex};
use anyhow::Result;
use once_cell::sync::Lazy;
use crate::get_path::get_path;
use super::MediaType;
use std::vec::Vec;
use crate::GLOBAL_RUNTIME;
use super::volume::get_volume;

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
        // 用于控制视频全屏和音频无窗口播放
        let mut command = String::new();
        let mut ffmpeg_args: Vec<&str> = Vec::new();
        let mut ffplay_args: Vec<&str> = Vec::new();
        let mut volume = String::new();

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

                ffplay_args.push("-fs");
                ffplay_args.push("-");
            }
            MediaType::Audio => {
                path_str = AUDIO_SDP_PATH.to_str().unwrap().to_string();
                ffmpeg_args.push(&path_str);
                ffmpeg_args.push("-f");
                ffmpeg_args.push("nut");
                ffmpeg_args.push("-");

                ffplay_args.push("-nodisp");

                command = "-nodisp".to_string();
                volume = GLOBAL_RUNTIME.block_on(get_volume()).to_string();
                ffplay_args.push("-volume");
                ffplay_args.push(&volume);
                ffplay_args.push("-");
            }
        }

        let mut ffmpeg_child = Command::new("ffmpeg")
            .args(ffmpeg_args)
            .stdout(std::process::Stdio::piped())
            .spawn()?; // 非阻塞启动

        let ffmpeg_stdout = ffmpeg_child.stdout.take().unwrap();

        let mut ffplay_child = Command::new("ffplay")
            .args(ffplay_args)
            .stdin(ffmpeg_stdout)
            .spawn()?; // 非阻塞启动

        let mut list = self.processes.lock().unwrap();
        list.push(ffplay_child); // 将子进程添加到列表中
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
