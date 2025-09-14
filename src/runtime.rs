// 在这里获得tokio的runtime，方便在全局使用
use once_cell::sync::Lazy;
use tokio::runtime::Runtime;

pub static GLOBAL_RUNTIME: Lazy<Runtime> = Lazy::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to build Tokio runtime")
});
