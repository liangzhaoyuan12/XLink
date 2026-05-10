use once_cell::sync::Lazy;
use tokio::sync::Mutex;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use std::sync::Arc;

// 用于发送手柄连接状态的通道(连接或断开)
// 使用 unbounded 以便在 SDL2 线程中直接同步发送
pub static CONNECT_STATUS_CHANNEL: Lazy<(UnboundedSender<String>, Arc<Mutex<UnboundedReceiver<String>>>)> = Lazy::new(|| {
    let (tx, rx) = unbounded_channel();
    (tx, Arc::new(Mutex::new(rx)))
});

// 发送手柄摇杆数据的通道
// 不需要异步, 同步可直接调用
// L摇杆, R摇杆, L扳机, R扳机
pub static AXIS_CHANNEL: Lazy<(UnboundedSender<String>, Mutex<UnboundedReceiver<String>>)> = Lazy::new(|| {
    let (tx, rx) = unbounded_channel::<String>();
    (tx, Mutex::new(rx))
});
pub static BUTTON_CHANNEL: Lazy<(UnboundedSender<String>, Mutex<UnboundedReceiver<String>>)> = Lazy::new(|| {
    let (tx, rx) = unbounded_channel::<String>();
    (tx, Mutex::new(rx))
});
