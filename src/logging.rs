use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// 初始化日志系统
/// - 通过 RUST_LOG 环境变量控制日志级别，默认 info
/// - systemd 环境自动输出到 journald
/// - 非 systemd 环境输出到 stdout
pub fn init() {
    // 检测是否运行在 systemd 环境下
    let is_systemd = std::env::var("INVOCATION_ID").is_ok()
        || std::env::var("JOURNAL_STREAM").is_ok();

    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new("info,XLink=debug")
    });

    if is_systemd {
        // systemd 环境：输出到 journald
        match tracing_journald::layer() {
            Ok(layer) => {
                tracing_subscriber::registry()
                    .with(env_filter)
                    .with(layer)
                    .init();
                tracing::error!("[logging] 日志输出到 systemd journal");
            }
            Err(e) => {
                tracing::error!("[logging] journald 初始化失败({e})，回退到 stdout");
                tracing_subscriber::registry()
                    .with(env_filter)
                    .with(fmt::layer().with_target(true).with_ansi(true))
                    .init();
            }
        }
    } else {
        // 开发环境：输出到 stdout
        tracing_subscriber::registry()
            .with(env_filter)
            .with(
                fmt::layer()
                    .with_target(true)
                    .with_ansi(true)
                    .with_file(true)
                    .with_line_number(true),
            )
            .init();
    }
}
