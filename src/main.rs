#![allow(static_mut_refs)]
#![allow(warnings)]

use crate::web_api::axum_manager::axum_init;
use crate::controller::controller_event;
use api::get_jwt::jwt_init;
use rustls::crypto::ring;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use runtime::GLOBAL_RUNTIME;
use tracing::{info, error};

mod api;
mod db;
mod web_api;
mod get_path;
mod web_rtc;
mod media;
mod controller;
mod runtime;
mod logging;
mod http_client;
mod types;

// 全局关闭标志
pub static SHUTDOWN_FLAG: std::sync::LazyLock<Arc<AtomicBool>> =
    std::sync::LazyLock::new(|| Arc::new(AtomicBool::new(false)));

fn main() {
    logging::init();
    info!("程序启动");

    ring::default_provider().install_default().unwrap();

    // 注册信号处理器（Ctrl+C / SIGTERM）
    let shutdown_flag = SHUTDOWN_FLAG.clone();
    ctrlc::set_handler(move || {
        info!("收到退出信号，开始优雅关闭...");
        shutdown_flag.store(true, Ordering::SeqCst);
    }).expect("设置 Ctrl+C 处理器失败");

    GLOBAL_RUNTIME.spawn(async {
        jwt_init().await;
        axum_init().await;
        info!("Axum 服务已启动");
    });

    controller_event::handle_controller_event();

    // 退出前清理
    info!("程序退出");
}
