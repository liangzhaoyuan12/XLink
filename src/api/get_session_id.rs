// 3.1 开始session(获取session_id)
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::api::get_stream_token::get_stream_token;
use anyhow::{anyhow, Result};

#[derive(Debug, Serialize, Deserialize)]
struct payload {
    clientSessionId: String,
    titleId: String,
    systemUpdateGroup: String,
    settings: Settings,
    serverId: String,
    fallbackRegionNames: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Settings {
    nanoVersion: String,
    enableTextToSpeech: bool,
    highContrast: u8,
    locale: String,
    useIceConnection: bool,
    timezoneOffsetMinutes: i32,
    sdkType: String,
    osName: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct response {
    sessionId: String,
    sessionPath: String,
    state: String,
}

pub async fn get_session_id(host_id: String) -> Result<String> {
    let device_info = r#"
    {
        "appInfo": {
            "env": {
                "clientAppId": "Microsoft.GamingApp",
                "clientAppType": "native",
                "clientAppVersion": "2203.1001.4.0",
                "clientSdkVersion": "8.5.2",
                "httpEnvironment": "prod",
                "sdkInstallId": ""
            }
        },
        "dev": {
            "hw": {
                "make": "Microsoft",
                "model": "Surface Pro",
                "sdktype": "native"
            },
            "os": {
                "name": "Windows 11",
                "ver": "22631.2715",
                "platform": "desktop"
            },
            "displayInfo": {
                "dimensions": {
                    "widthInPixels": 1920,
                    "heightInPixels": 1080
                },
                "pixelDensity": {
                    "dpiX": 1,
                    "dpiY": 1
                }
            }
        }
    }"#;
    let device_info = device_info.replace("\n", "to");

    let payload = payload{
        clientSessionId: "".to_string(),
        titleId: "".to_string(),
        systemUpdateGroup: "".to_string(),
        settings: Settings{
            nanoVersion: "V3;WebrtcTransport.dll".to_string(),
            enableTextToSpeech: false,
            highContrast: 0,
            locale: "en-US".to_string(),
            useIceConnection: false,
            timezoneOffsetMinutes: 120,
            sdkType: "web".to_string(),
            osName: "windows".to_string(),
        },
        serverId: host_id,
        fallbackRegionNames: vec![],
    };
    let payload = serde_json::to_string(&payload).unwrap();

    let client = Client::new();

    let stream_token = get_stream_token().await.unwrap();
    let Authorization = format!("Bearer {stream_token}");

    let response = client.post("https://uks.core.gssv-play-prodxhome.xboxlive.com/v5/sessions/home/play")
        .header("Content-Type", "application/json")
        .header("X-MS-Device-Info", device_info)
        .header("Authorization", Authorization)
        .body(payload)
        .send().await.unwrap();
    let response_code = response.status().as_u16();
    let response_text = response.text().await.unwrap();

    match response_code {
        200 => {
            let response:response = serde_json::from_str(&response_text).unwrap();
            return Ok(response.sessionId);
        }
        _ => {
            return Err(anyhow!("session_id fail to get, status code:{}", response_code));
        }
    }
    
}