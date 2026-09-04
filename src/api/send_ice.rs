use serde::Serialize;
use reqwest::Client;
use webrtc::ice_transport::ice_candidate::RTCIceCandidate;
use crate::api::get_stream_token::get_stream_token;
use crate::api::get_session_id::get_session_id;
use webrtc::ice_transport::ice_candidate::RTCIceCandidateInit;
use anyhow::{Result, anyhow};
use tracing::{info, debug, error};

#[derive(Serialize)]
struct IceCandidatePayload {
    candidate: String,
    sdp_mid: Option<String>,
    sdp_mline_index: Option<u16>,
}

#[derive(Serialize)]
struct IceCandidatesRequest {
    iceCandidates: Vec<IceCandidatePayload>,
}

pub async fn send_ice(ice_candidates: Vec<RTCIceCandidate>) -> Result<()>{
    info!(candidate_count = ice_candidates.len(), "send_ice: 开始发送 ICE candidates");

    let session_id = get_session_id(None).await?;
    let url = format!("https://uks.core.gssv-play-prodxhome.xboxlive.com/v5/sessions/home/{}/ice", session_id);
    debug!(url = %url, session_id = %session_id, candidate_count = ice_candidates.len(), "send_ice: 请求URL已构建");
    let client = Client::new();
    let Authorization = format!("Bearer {}", get_stream_token().await?);

    let candidate_count = ice_candidates.len();
    let payload = {
        let cache = ice_candidates;
        let cache:Vec<RTCIceCandidateInit> = cache.iter().map(|c| {
            return c.to_json()
                .unwrap_or_else(|e| {
                    tracing::error!(error = %e, "Failed to convert ICE candidate to JSON");
                    RTCIceCandidateInit::default()
                });
        }).collect();
        let candidates: Vec<IceCandidatePayload> = cache.iter().map(|c| IceCandidatePayload {
            candidate: c.candidate.clone(),
            sdp_mid: c.sdp_mid.clone(),
            sdp_mline_index: c.sdp_mline_index,
        }).collect();

        IceCandidatesRequest { iceCandidates: candidates }
    };
    let response = client.post(url)
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .header("Authorization", Authorization)
        .json(&payload)
        .send().await?;
    let response_code = response.status().as_u16();
    if (response_code < 200 || response_code > 299) {
        error!(response_code = response_code, "send_ice: 发送 ICE candidates 失败");
        return Err(anyhow!("Failed to send ICE candidates. Response code: {response_code}"));
    }
    info!(candidate_count, "send_ice: 发送 ICE candidates 成功");
    return Ok(());
}