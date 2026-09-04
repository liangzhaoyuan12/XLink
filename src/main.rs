#![allow(static_mut_refs)]
#![allow(warnings)]

use crate::web_api::axum_manager::axum_init;
use crate::controller::controller_event;
use api::get_jwt::jwt_init;
use rustls::crypto::ring;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use runtime::GLOBAL_RUNTIME;
use web_rtc::close::close;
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

// 全局关闭标志
pub static SHUTDOWN_FLAG: std::sync::LazyLock<Arc<AtomicBool>> =
    std::sync::LazyLock::new(|| Arc::new(AtomicBool::new(false)));

fn main() {
    // 初始化日志系统（必须最先调用）
    logging::init();
    info!("程序启动");

    ring::default_provider().install_default().expect("Failed to install default crypto provider");
    GLOBAL_RUNTIME.block_on(async_main());
}

async fn async_main() {
    info!("async_main 入口");
    jwt_init().await;

    // 启动 SDL2 手柄事件监听线程
    let sdl_shutdown = SHUTDOWN_FLAG.clone();
    let sdl_handle = std::thread::spawn(move || {
        controller_event::handle_controller_event(sdl_shutdown);
    });

    // 启动 Axum 服务
    let (axum_shutdown_tx, axum_shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    GLOBAL_RUNTIME.spawn(async move {
        axum_init(axum_shutdown_rx).await;
    });
    info!("Axum 服务已启动");

    // 等待 Ctrl+C 信号
    tokio::signal::ctrl_c().await.ok();
    info!("接收到 Ctrl+C，正在关闭...");

    // 通知所有组件关闭
    SHUTDOWN_FLAG.store(true, Ordering::SeqCst);
    let _ = axum_shutdown_tx.send(());

    // 如果正在串流，关闭会话
    close().await;

    // 等待 SDL2 线程退出
    let _ = sdl_handle.join();

    info!("程序已完全关闭");
}
