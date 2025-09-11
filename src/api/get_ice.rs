// 3.10 设置远程ICECandidates
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::api::get_session_id::get_session_id;
use crate::api::get_stream_token::get_stream_token;
use webrtc::{ice_transport::ice_candidate::RTCIceCandidateInit};
use anyhow::{Result, anyhow};
use webrtc::peer_connection::RTCPeerConnection;

#[derive(Debug, Deserialize)]
struct IceQueryResponse {
    exchangeResponse: String
}
#[derive(Debug, Deserialize)]
struct IceExchange {
    iceCandidates: Vec<IceCandidateInit>
}

#[derive(Debug, Deserialize)]
struct IceCandidateInit {
    candidate: String,
    sdpMid: Option<String>,
    sdpMLineIndex: Option<u16>,
}

pub async fn get_ice(peer_connection: &RTCPeerConnection) -> Result<()> {
    let client = Client::new();
    let session_id = get_session_id(None).await.unwrap();
    let stream_token = get_stream_token().await.unwrap();
    let Authorization = format!("Bearer {}", stream_token);
    let url = format!("https://uks.core.gssv-play-prodxhome.xboxlive.com/v5/sessions/home/{}/ice",session_id);
    let response = client.get(url)
        .header("Content-Type", "application/json")
        .header("Authorization", Authorization)
        .send().await.unwrap();
    match response.status().as_u16() {
        200 =>{
            let response: IceQueryResponse = serde_json::from_str(response.text().await.unwrap().as_str()).unwrap();
            let exchangeResponse = response.exchangeResponse;
            let ice_exchange: IceExchange = serde_json::from_str(&exchangeResponse).unwrap();
            let ice_candidates = ice_exchange.iceCandidates;
            for ice_candidate in ice_candidates {
                let candidate = RTCIceCandidateInit {
                    candidate: ice_candidate.candidate,
                    sdp_mid: ice_candidate.sdpMid,
                    sdp_mline_index: ice_candidate.sdpMLineIndex,
                    ..Default::default()
                };
                peer_connection.add_ice_candidate(candidate).await.unwrap();
            }
            return Ok(());
        }
        _ => {
            return Err(anyhow!("failed to get ice candidates, response status: {}", response.status().as_u16()));
        }
    }
}
