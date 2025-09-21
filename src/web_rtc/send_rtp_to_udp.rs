use webrtc::rtp::{packet::Packet, header::Header};
use webrtc_util::Marshal;
use std::sync::Arc;
use tokio::net::UdpSocket;
use webrtc::track::track_remote::TrackRemote;

/// 构造单一 NALU 的 RTP 包
fn build_nalu_packet(
    nalu: &[u8],
    ssrc: u32,
    seq: u16,
    timestamp: u32,
    payload_type: u8,
    marker: bool,
) -> Packet {
    Packet {
        header: Header {
            version: 2,
            payload_type,
            sequence_number: seq,
            timestamp,
            ssrc,
            marker,
            ..Default::default()
        },
        payload: nalu.to_vec().into(),
    }
}

/// 判断是否是关键帧（IDR）的起始包，支持单一 NAL 和 FU-A 分片格式
fn is_idr_start(payload: &[u8]) -> bool {
    if payload.is_empty() {
        return false;
    }

    let nal_type = payload[0] & 0x1F;

    match nal_type {
        5 => true, // 单一 NAL 单元，IDR
        28 => {
            // FU-A 分片格式
            if payload.len() < 2 {
                return false;
            }
            let fu_header = payload[1];
            let start_bit = fu_header & 0x80 != 0;
            let nal_unit_type = fu_header & 0x1F;
            start_bit && nal_unit_type == 5
        }
        _ => false,
    }
}

/// 主函数：转发 WebRTC RTP 包到 UDP，并在关键帧前插入 SPS/PPS
pub async fn send_rtp_to_udp(
    track: Arc<TrackRemote>,
    target_addr: &str,
    sps: Vec<u8>,
    pps: Vec<u8>,
    payload_type: u8,
) {
    let socket = UdpSocket::bind("0.0.0.0:0").await.unwrap();

    let ssrc = 0x12345678;
    let mut sequence_number: u16 = 1;
    let mut last_timestamp = 0;

    loop {
        match track.read_rtp().await {
            Ok(packet) => {
                let rtp_packet = packet.0;
                let payload = &rtp_packet.payload;
                let current_timestamp = rtp_packet.header.timestamp;
                
                // 只有在检测到关键帧的起始包，并且时间戳发生变化时，才发送 SPS/PPS
                if is_idr_start(payload) && current_timestamp != last_timestamp {
                    println!("检测到关键帧，发送 SPS/PPS ...");

                    // 发送 SPS 包
                    let sps_packet = build_nalu_packet(
                        &sps,
                        ssrc,
                        sequence_number,
                        current_timestamp,
                        payload_type,
                        false, // SPS/PPS 并非帧的结束，Marker 位为 false
                    );
                    socket.send_to(&sps_packet.marshal().unwrap(), target_addr).await.unwrap();
                    sequence_number += 1;

                    // 发送 PPS 包
                    let pps_packet = build_nalu_packet(
                        &pps,
                        ssrc,
                        sequence_number,
                        current_timestamp,
                        payload_type,
                        false, // PPS 并非帧的结束，Marker 位为 false
                    );
                    socket.send_to(&pps_packet.marshal().unwrap(), target_addr).await.unwrap();
                    sequence_number += 1;
                    
                    last_timestamp = current_timestamp;
                }

                // 转发原始 RTP 包（重写序列号、SSRC）
                let mut forwarded_packet = rtp_packet.clone();
                forwarded_packet.header.sequence_number = sequence_number;
                forwarded_packet.header.ssrc = ssrc;
                
                let raw_forwarded_packet = forwarded_packet.marshal().unwrap();
                socket.send_to(&raw_forwarded_packet, target_addr).await.unwrap();
                sequence_number += 1;
            }
            Err(err) => {
                eprintln!("❌ RTP 读取失败: {:?}", err);
                break;
            }
        }
    }
}