#![allow(static_mut_refs)]


use p256::ecdsa::SigningKey;
use p256::elliptic_curve::sec1::ToEncodedPoint;
use rand::rngs::OsRng;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use tokio;
use serde_json::json;

use crate::api::get_jwt::jwt;
use crate::db::{db_delete::db_delete, db_insert::db_insert, db_select::db_select};
use crate::web_api::axum_manager::axum_init;
use api::get_jwt::jwt_instance;
use runtime::GLOBAL_RUNTIME;
use crate::controller::controller_event;

mod api;
mod db;
mod web_api;
mod get_path;
mod web_rtc;
mod media;
mod controller;
mod runtime;


fn main() {
    // let jwt = &*jwt_instance;
    // println!("jwt:{:?}\n", jwt);

    // let sig = api::get_signature::get_signature("https://device.auth.xboxlive.com/device/authenticate", "", "test", &jwt_instance);
    // println!("sig:{}", sig);

    // let device_token = api::get_device_token::get_device_token().await.unwrap();
    // println!("device_token:{}", device_token);

    // let code_challenge = api::get_code_challange::code_challenge::new();
    // println!("{:?}", code_challenge);

    // db_insert("test", "This is a test message").await.unwrap();
    // let config = db_select("test").await.unwrap();
    // println!("{:?}", config);
    // db_delete("test").await.unwrap();

    // if let Ok(config) = db_select("test") {
    //     println!("{:?}", config);
    // } else {
    //     println!("No config found");
    // }

    // println!("{}",jwt.x_b64);

    // 启动 Axum 服务（异步）
    // std::thread::spawn(|| {
    //     tokio::runtime::Runtime::new().unwrap().block_on(async {
    //         axum_init().await;
    //         println!("Axum 服务已启动");
    //     });
    // });
    GLOBAL_RUNTIME.spawn(async {
        axum_init().await;
        println!("Axum 服务已启动");
    });
    controller_event::handle_controller_event();
}