use std::str::FromStr;

use serde::{Serialize, Deserialize};
use reqwest::Client;
use crate::{api::get_user_token::get_user_token, db::db_select::db_select};
use crate::api::get_device_token::get_device_token;
use crate::api::get_jwt::jwt_instance;
use crate::api::get_signature::get_signature;
use crate::db::db_insert::db_insert;
use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};

/* 发送结构体 */
#[derive(Serialize, Deserialize, Debug)]
struct payload {
    AccessToken: String,
    AppId: String,
    DeviceToken: String,
    SandBox: String,
    SiteName: String,
    UseModernGamertag: bool,
    ProofKey: ProofKey,
}
#[derive(Serialize, Deserialize, Debug)]
struct ProofKey {
    r#use: String,
    alg: String,
    kty: String,
    crv: String,
    x: String,
    y: String,
}
/* 接收结构体 */
#[derive(Debug, Serialize, Deserialize)]
pub struct XboxAuthResponse {
    pub DeviceToken: String,
    pub TitleToken: TitleToken,
    pub UserToken: UserToken,
    pub AuthorizationToken: AuthorizationToken,
    pub WebPage: String,
    pub Sandbox: String,
    pub UseModernGamertag: bool,
    pub Flow: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TitleToken {
    pub DisplayClaims: TitleDisplayClaims,
    pub IssueInstant: String,
    pub NotAfter: String,
    pub Token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserToken {
    pub DisplayClaims: UserDisplayClaims,
    pub IssueInstant: String,
    pub NotAfter: String,
    pub Token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthorizationToken {
    pub DisplayClaims: AuthorizationDisplayClaims,
    pub IssueInstant: String,
    pub NotAfter: String,
    pub Token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TitleDisplayClaims {
    pub xti: XtiClaims,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct XtiClaims {
    pub tid: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserDisplayClaims {
    pub xui: Vec<XuiUserClaims>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct XuiUserClaims {
    pub uhs: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthorizationDisplayClaims {
    pub xui: Vec<XuiAuthorizationClaims>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct XuiAuthorizationClaims {
    pub gtg: String,
    pub xid: String,
    pub uhs: String,
    pub mgt: String,
    pub umg: String,
    pub agg: String,
    pub usr: String,
    pub prv: String,
}


pub async fn get_sisu_token() -> Result<String> {
    {
        // 检查数据库的sisu_token是否过期
        if let Ok(not_after) = db_select("sisu_token_not_after").await {
            let not_after:DateTime<Utc> = DateTime::from_str(&not_after.value).unwrap();
            let now = Utc::now();
            if(now < not_after){
                // 没过期，直接返回
                return Ok(db_select("sisu_token").await.unwrap().value);
            }
        }
    }
    let payload = payload {
        AccessToken: get_user_token().await.unwrap(),
        AppId: "000000004c20a908".to_string(),
        DeviceToken: get_device_token().await.unwrap(),
        SandBox: "RETAIL".to_string(),
        SiteName: "user.auth.xboxlive.com".to_string(),
        UseModernGamertag: true,
        ProofKey: ProofKey {
            r#use: "sig".to_string(),
            alg: "ES256".to_string(),
            kty: "EC".to_string(),
            crv: "P-256".to_string(),
            x: jwt_instance.x_b64.clone(),
            y: jwt_instance.y_b64.clone(),
        }
    };
    let body = serde_json::to_string(&payload).unwrap();

    let client = Client::new();
    let response = client.post("https://sisu.xboxlive.com/authorize")
        .header("x-xbl-contract-version", "1")
        .header("Cache-Control", "no-store, must-revalidate, no-cache")
        .header("Signature", get_signature("https://sisu.xboxlive.com/authorize", "", &body))
        .body(body)
        .send().await.unwrap();

    let response_code = response.status().as_u16();
    let response_body = response.text().await.unwrap();

    match response_code {
        200 => {
            let response_structure:XboxAuthResponse = serde_json::from_str(&response_body).unwrap();
            db_insert("sisu_token", &response_structure.TitleToken.Token).await.unwrap();
            db_insert("sisu_token_not_after", &response_structure.TitleToken.NotAfter).await.unwrap();
            return Ok(response_structure.TitleToken.Token);
        }
        _ => {
            return Err(anyhow!("failed to get sisu token, response code: {}",response_code));
        }
    }
}