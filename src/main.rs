use p256::ecdsa::SigningKey;
use p256::elliptic_curve::sec1::ToEncodedPoint;
use rand::rngs::OsRng;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rusqlite::config;
use tokio;
use serde_json::json;

use crate::db::{db_delete::db_delete, db_insert::db_insert, db_select::db_select};

mod api;
mod db;

#[tokio::main]
async fn main() {
    // let jwt = api::get_jwt::generate_jwt();
    // println!("jwt:{:?}\n", jwt);

    // let sig = api::get_signature::generate_signature("https://device.auth.xboxlive.com/device/authenticate", "", "test", &jwt);
    // println!("sig:{}", sig);

    // let device_token = api::get_device_token::get_device_token(&jwt).await.unwrap();
    // println!("device_token:{}", device_token);

    // let code_challenge = api::get_code_challange::code_challenge::new();
    // println!("{:?}", code_challenge);

    // db_insert("test", "This is a test message").unwrap();
    // let config = db_select("test").unwrap();
    // println!("{:?}", config);
    // db_delete("test").unwrap();

    if let Ok(config) = db_select("test") {
        println!("{:?}", config);
    } else {
        println!("No config found");
    }
    
}