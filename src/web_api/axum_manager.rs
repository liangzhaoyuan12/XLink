use axum::{ routing::{delete, get, post},  Router};
use tower_http::services::{ServeDir, ServeFile};
use crate::get_path::get_path;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use std::net::SocketAddr;
use tower_http::trace::DefaultMakeSpan;
use super::sisu_login_url::{get_sisu_login_url, set_sisu_code_and_state};
use super::stream_start_or_stop::{stream_start, stream_stop};
use super::setting::{get_setting, set_setting, logout};
use super::console::{_get_console, _save_console};
use super::auth_callback::auth_callback;
use tracing::{info, error, debug};

pub async fn axum_init(shutdown_rx: tokio::sync::oneshot::Receiver<()>, shutdown_done: tokio::sync::oneshot::Sender<()>) {
    let static_path = get_path().join("static");
    if !static_path.exists() {
        std::fs::create_dir_all(static_path.clone()).expect("Failed to create static directory");
    }

    let static_service = Router::new()
        .fallback_service(
            ServeDir::new(static_path.clone())
                .not_found_service(ServeFile::new(static_path.join("index.html")))
        );

    let app = Router::new()
        .route("/api/get_sisu_login_url", get(get_sisu_login_url))
        .route("/api/set_sisu_code_and_state", post(set_sisu_code_and_state))
        .route("/api/stream_start", get(stream_start))
        .route("/api/stream_stop", get(stream_stop))
        .route("/api/setting", get(get_setting).post(set_setting))
        .route("/api/logout", delete(logout))
        .route("/api/console", get(_get_console).post(_save_console))
        .route("/api/auth-callback", get(auth_callback))
        .fallback_service(static_service)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::default().include_headers(true)),
        );

    let addr = "0.0.0.0:3200";
    info!(addr = %addr, "Axum 服务启动");

    let listener = TcpListener::bind(addr).await.expect("Failed to bind TCP listener");
    debug!(addr = %listener.local_addr().expect("Failed to get listener address"), "TCP listener 就绪");

    let server = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal(shutdown_rx));

    if let Err(e) = server.await {
        error!(error = %e, "Axum 服务器错误");
    }

    info!("Axum 服务器已完全关闭");
    // 通知主流程服务器已停止
    let _ = shutdown_done.send(());
}

async fn shutdown_signal(shutdown_rx: tokio::sync::oneshot::Receiver<()>) {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .ok();
    };

    let external = async {
        shutdown_rx.await.ok();
    };

    tokio::select! {
        _ = ctrl_c => {},
        _ = external => {},
    }
    // 不再 sleep: 每多等 1 秒, systemctl stop 就多卡 1 秒
}
