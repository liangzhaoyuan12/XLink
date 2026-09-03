use once_cell::sync::Lazy;
use reqwest::Client;

/// 全局 HTTP 客户端单例
/// 复用连接池，避免每次请求都新建 Client
pub static HTTP_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .pool_max_idle_per_host(10)
        .pool_idle_timeout(std::time::Duration::from_secs(30))
        .build()
        .expect("Failed to create HTTP client")
});
