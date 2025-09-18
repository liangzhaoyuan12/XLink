use axum::{extract::Request, routing::{get, post}, serve, Router, ServiceExt};
use std::path::PathBuf;
use tower_http::services::{ServeDir, ServeFile};
use crate::get_path::get_path;
use tokio::net::TcpListener;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use tokio::sync::broadcast;
use super::*;
use crate::web_api::web_socket::ws_handler;
use axum::routing::any;
use super::sisu_login_url::{get_sisu_login_url, set_sisu_code_and_state};
use super::stream_start_or_stop::{stream_start, stream_stop};

pub async fn axum_init() {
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
    if(!static_path.exists()){
        std::fs::create_dir_all(static_path.clone()).unwrap();
    }


    let static_service = Router::new()
        .fallback_service(
            ServeDir::new(static_path.clone())
                .not_found_service(ServeFile::new(static_path.join("index.html")))
        );
    
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/get_sisu_login_url", get(get_sisu_login_url))
        .route("/set_sisu_code_and_state", post(set_sisu_code_and_state))
        .route("/stream_start", get(stream_start))
        .route("/stream_stop", get(stream_stop))
        .fallback_service(static_service)
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::default().include_headers(true)),
        );
    let addr = "0.0.0.0:3200";

    println!("🚀 服务已启动：http://{}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();

    tracing::debug!("listening on {}", listener.local_addr().unwrap());

    // 启动 Axum 服务
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();

}
