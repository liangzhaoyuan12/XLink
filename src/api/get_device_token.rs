use std::{collections::HashMap, rc, str::FromStr};

use serde::{Serialize, Deserialize};
use uuid::Uuid;

/// 顶层认证请求结构体（字段名与JSON完全一致）
#[derive(Debug, Serialize, Deserialize)]
pub struct AuthRequest {
    pub Properties: Properties,
    pub RelyingParty: String,
    pub TokenType: String,
}

/// Properties字段结构体
#[derive(Debug, Serialize, Deserialize)]
pub struct Properties {
    pub AuthMethod: String,
    pub Id: String, // 格式为"{UUID}"
    pub DeviceType: String,
    pub SerialNumber: String, // 格式为"{UUID}"
    pub Version: String,
    pub ProofKey: ProofKey,
}

/// ProofKey字段结构体
#[derive(Debug, Serialize, Deserialize)]
pub struct ProofKey {
    #[serde(rename = "use")] // 特殊处理：JSON中是小写use，与Rust关键字冲突
    pub Use: String,
    pub alg: String,
    pub kty: String,
    pub crv: String,
    pub x: String,
    pub y: String,
}

impl AuthRequest {
    /// 创建一个新的认证请求实例
    pub fn new(jwt_x_b64: String, jwt_y_b64: String) -> Self {
        // 生成UUID并格式化为"{UUID}"形式
        let uuid_structure = get_uuid();
        let uuid_device_id = uuid_structure.uuid_device_id;
        let uuid_device_id = format!("{{{}}}", uuid_device_id);
        let uuid_serial_number = format!("{{{}}}", uuid_structure.uuid_serial_number);

        AuthRequest {
            Properties: Properties {
                AuthMethod: "ProofOfPossession".to_string(),
                Id: uuid_device_id,
                DeviceType: "Android".to_string(),
                SerialNumber: uuid_serial_number,
                Version: "15.0".to_string(),
                ProofKey: ProofKey {
                    Use: "sig".to_string(),
                    alg: "ES256".to_string(),
                    kty: "EC".to_string(),
                    crv: "P-256".to_string(),
                    x: jwt_x_b64,
                    y: jwt_y_b64,
                },
            },
            RelyingParty: "http://auth.xboxlive.com".to_string(),
            TokenType: "JWT".to_string(),
        }
    }
}

#[derive(Debug,Serialize,Deserialize)]
struct response_token{
    NotAfter:String,
    Token:String
}

use serde_json::json;
use tokio;
use reqwest::Client;
use crate::{api::{get_signature::generate_signature, get_uuid::get_uuid}, db::{db_insert::db_insert, db_select::db_select}};

use super::*;
use chrono::{DateTime, Utc};

pub async fn get_device_token(jwt_structure: &jwt) -> Result<String, Box<dyn std::error::Error>> {

    { // 检查数据库中的device_token是否过期

        if let Ok(config) = db_select("device_token_not_after") {
            let expiry:DateTime<Utc> = DateTime::from_str(&config.value).expect("invalid datetime format");
            let now = Utc::now();
            if(now < expiry){
                // 没过期，直接返回
                return Ok(db_select("device_token").unwrap().value);
            }
        }
    }

    let client = Client::new();
    let x_b64 = jwt_structure.x_b64.clone();
    let y_b64 = jwt_structure.y_b64.clone();
    let auth_request = AuthRequest::new(x_b64, y_b64);

    let body = serde_json::to_string_pretty(&auth_request)?;

    println!("body:{}", body);

    let response = client.post("https://device.auth.xboxlive.com/device/authenticate")
        .header("x-xbl-contract-version", "1")
        .header("Cache-Control", "no-store, must-revalidate, no-cache")
        .header("Signature", generate_signature("https://device.auth.xboxlive.com/device/authenticate", "", &body, jwt_structure))
        // .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/139.0.0.0 Safari/537.36")
        .body(body)
        .send().await?;
        // .status().as_str().to_string();
        // .text().await?.to_string();

    let response_code :u16= response.status().as_str().to_string().parse().unwrap();
    let response_text = response.text().await?;

    println!("Device Auth Response: {}", response_text);

    match response_code {
        200 => {
            let token:response_token = serde_json::from_str(&response_text)?;
            db_insert("device_token", &token.Token).unwrap();
            db_insert("device_token_not_after", &token.NotAfter).unwrap();
            return Ok(token.Token);
        }
        403 => {
            return Err("the server prohibit, you may visit for too many times".into());
        }
        _ => {
            return Err("unknown error".into());
        }
    }

}