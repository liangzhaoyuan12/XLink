

pub mod init;
pub mod check_status;
pub mod send_rtp_to_udp;
pub mod divide_audio_video;
pub mod code_rate;
pub mod close;
pub mod channel;
pub mod turn;
pub mod off_line_time; //离线时间



pub static video_addr: &str = "127.0.0.1:6000";
pub static audio_addr: &str = "127.0.0.1:6002";