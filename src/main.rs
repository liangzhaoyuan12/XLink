#![allow(static_mut_refs)]
#![allow(warnings)]

use crate::web_api::axum_manager::axum_init;
use crate::controller::controller_event;
use api::get_jwt::jwt_init;
use rustls::crypto::ring;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use runtime::GLOBAL_RUNTIME;
use web_rtc::close::close;
use tokio::sync::oneshot;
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
    // 必须在 SDL2 初始化之前关闭 SDL 的信号接管（见 disable_sdl_signal_handlers 注释）
    disable_sdl_signal_handlers();

    // 初始化日志系统（必须最先调用）
    logging::init();
    info!("程序启动");

    ring::default_provider().install_default().expect("Failed to install default crypto provider");
    GLOBAL_RUNTIME.block_on(async_main());

    info!("async_main 已返回, 进程退出");
    // process::exit 不会刷新 stdio 缓冲, 先手动 flush 避免丢失最后的日志
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    // 兜底: static 的 runtime / 后台线程不会随 main 返回而结束,
    // 这里直接退出, 避免任何残留线程(SDL/tokio worker)把进程拖住
    std::process::exit(0);
}

/// SDL2 在初始化时默认会安装自己的 SIGINT / SIGTERM handler,
/// 把它们转换成 SDL_QUIT 事件, 这会导致:
///   - systemctl stop (SIGTERM) 收不到 -> 一直卡住直到 TimeoutStopSec 后被 SIGKILL
///   - 手动 kill <pid> (SIGTERM) 同样无效, 只能 kill -9
/// 用环境变量 + hint 双重关闭该行为, 把信号交还给 tokio。
fn disable_sdl_signal_handlers() {
    #[cfg(unix)]
    unsafe {
        std::env::set_var("SDL_NO_SIGNAL_HANDLERS", "1");
    }
    let _ = sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
}

async fn async_main() {
    info!("async_main 入口");
    jwt_init().await;

    // 先注册信号监听, 再启动 SDL 线程, 保证 tokio 的 handler 最后安装
    let shutdown_signal = ShutdownSignal::register();

    // 启动 SDL2 手柄事件监听线程
    let sdl_shutdown = SHUTDOWN_FLAG.clone();
    let sdl_handle = std::thread::spawn(move || {
        controller_event::handle_controller_event(sdl_shutdown);
    });

    // 启动 Axum 服务
    let (axum_shutdown_tx, axum_shutdown_rx) = oneshot::channel::<()>();
    let (axum_done_tx, axum_done_rx) = oneshot::channel::<()>();
    GLOBAL_RUNTIME.spawn(async move {
        axum_init(axum_shutdown_rx, axum_done_tx).await;
    });
    info!("Axum 服务已启动");

    // 同时等待 SIGTERM(systemd stop) / SIGINT(Ctrl+C)
    let signal_name = shutdown_signal.wait().await;
    info!(signal = signal_name, "接收到停止信号, 正在关闭...");

    // 通知所有组件关闭
    SHUTDOWN_FLAG.store(true, Ordering::SeqCst);
    let _ = axum_shutdown_tx.send(());

    // 如果正在串流，关闭会话（带超时，避免网络请求卡死退出流程）
    match tokio::time::timeout(Duration::from_secs(5), close()).await {
        Ok(_) => info!("串流会话已关闭"),
        Err(_) => error!("关闭串流会话超时(5s), 强制继续退出"),
    }

    // 等待 Axum 优雅退出
    match tokio::time::timeout(Duration::from_secs(3), axum_done_rx).await {
        Ok(_) => info!("Axum 服务已停止"),
        Err(_) => error!("等待 Axum 停止超时(3s), 强制继续退出"),
    }

    // 等待 SDL2 线程退出（超时不再等待，进程退出时会回收）
    if join_with_timeout(sdl_handle, Duration::from_secs(3)) {
        info!("手柄事件监听线程已退出");
    } else {
        error!("等待手柄线程退出超时(3s), 强制退出");
    }

    info!("程序已完全关闭");
}

/// 停止信号监听。
/// systemd 的 `systemctl stop` 发送的是 KillSignal(默认 SIGTERM),
/// 只监听 ctrl_c(SIGINT) 会导致服务永远停不下来。
///
/// Linux 可捕获的退出信号这里全部接管:
///   SIGTERM(15) systemctl stop / kill <pid>
///   SIGINT(2)   Ctrl+C
///   SIGQUIT(3)  Ctrl+\ / kill -QUIT
///   SIGHUP(1)   终端挂断 / 部分发行版用它停止服务
/// 无法处理的两个（内核层面不可捕获，只能靠 systemd 超时后的 SIGKILL）:
///   SIGSTOP(19) 内核暂停进程，既不退出也无法被接管
///   SIGKILL(9)  强制终止
struct ShutdownSignal {
    #[cfg(unix)]
    term: Option<tokio::signal::unix::Signal>,
    #[cfg(unix)]
    int: Option<tokio::signal::unix::Signal>,
    #[cfg(unix)]
    quit: Option<tokio::signal::unix::Signal>,
    #[cfg(unix)]
    hup: Option<tokio::signal::unix::Signal>,
}

impl ShutdownSignal {
    fn register() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{signal, Signal, SignalKind};

            fn reg(name: &'static str, kind: SignalKind) -> Option<Signal> {
                match signal(kind) {
                    Ok(s) => Some(s),
                    Err(e) => {
                        error!(signal = name, error = %e, "注册信号监听失败");
                        None
                    }
                }
            }

            let term = reg("SIGTERM", SignalKind::terminate());
            let int = reg("SIGINT", SignalKind::interrupt());
            let quit = reg("SIGQUIT", SignalKind::quit());
            let hup = reg("SIGHUP", SignalKind::hangup());

            info!(
                sigterm = term.is_some(),
                sigint = int.is_some(),
                sigquit = quit.is_some(),
                sighup = hup.is_some(),
                "停止信号监听已注册"
            );
            ShutdownSignal { term, int, quit, hup }
        }
        #[cfg(not(unix))]
        {
            ShutdownSignal {}
        }
    }

    async fn wait(mut self) -> &'static str {
        #[cfg(unix)]
        {
            if self.term.is_none() && self.int.is_none() && self.quit.is_none() && self.hup.is_none() {
                tokio::signal::ctrl_c().await.ok();
                return "SIGINT";
            }

            async fn recv(slot: &mut Option<tokio::signal::unix::Signal>) {
                match slot {
                    Some(sig) => {
                        sig.recv().await;
                    }
                    None => std::future::pending::<()>().await,
                }
            }

            tokio::select! {
                _ = recv(&mut self.term) => "SIGTERM",
                _ = recv(&mut self.int) => "SIGINT",
                _ = recv(&mut self.quit) => "SIGQUIT",
                _ = recv(&mut self.hup) => "SIGHUP",
            }
        }
        #[cfg(not(unix))]
        {
            let _ = &mut self;
            tokio::signal::ctrl_c().await.ok();
            "SIGINT"
        }
    }
}

/// 带超时地等待线程结束，超时返回 false（线程仍在跑则由进程退出回收）
fn join_with_timeout(handle: std::thread::JoinHandle<()>, timeout: Duration) -> bool {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = handle.join();
        let _ = tx.send(());
    });
    matches!(rx.recv_timeout(timeout), Ok(()))
}
