use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn init() {
    let journald = tracing_journald::layer().ok();

    tracing_subscriber::registry()
        .with(journald)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(false)
                .with_ansi(false),
        )
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "info,xlink=debug".into()))
        .init();

    tracing::info!("[logging] 日志初始化完成");
}
