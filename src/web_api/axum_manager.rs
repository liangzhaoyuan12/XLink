use axum::{ routing::{delete, get, post},  Router};
use tower_http::services::{ServeDir, ServeFile};
use crate::get_path::get_path;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use std::net::SocketAddr;
use tower_http::trace::DefaultMakeSpan;
use super::sisu_login_url::{get_sisu_login_url, set_sisu_code_and_state};
use super::stream_start_or_stop::{stream_start, stream_stop};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use super::setting::{get_setting, set_setting, logout};
use super::console::{_get_console, _save_console};

pub async fn axum_init(shutdown_rx: tokio::sync::oneshot::Receiver<()>) {
    // 初始化日志
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                format!("{}=debug,tower_http=debug", env!("CARGO_CRATE_NAME")).into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let static_path = get_path().join("static");
    if !static_path.exists() {
        std::fs::create_dir_all(static_path.clone()).unwrap();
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
        .fallback_service(static_service)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::default().include_headers(true)),
        );
    
    let addr = "0.0.0.0:3200";
    println!("🚀 服务已启动：http://{}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    // 启动 Axum 服务，支持优雅关闭(由 main 发出的关闭信号或 Ctrl+C)
    let server = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal(shutdown_rx));

    if let Err(e) = server.await {
        eprintln!("服务器错误: {}", e);
    }
    
    println!("服务器已完全关闭");
}

// 处理关闭信号: 来自 main 的外部信号 或 Ctrl+C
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

    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
}
