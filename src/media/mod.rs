/**
 * sdp文件路径
 * 音频sdp文件路径: sdp/AudioSDP.sdp
 * 视频sdp文件路径: sdp/VideoSDP.sdp
 */


pub mod sdp;
// player_process通过media_ctrl来控制播放器
mod player_process;
pub mod media_ctrl;
pub mod volume;

// 默认播放视频和音频
static VIDEO_AVAILABLE_DEFAULT: bool = false;
static AUDIO_AVAILABLE_DEFAULT: bool = true;

enum MediaType {
    Video,
    Audio,
}