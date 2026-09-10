// 处理手柄的事件
// 通过channel.rs的线程通信通道发送手柄状态到异步任务
// 这个函数运行在独立的std线程中, 使用wait_event_timeout避免空转占满CPU
use super::channel;
use std::collections::HashMap;
use sdl2::controller::{Axis, Button, GameController};
use sdl2::event::Event;
use crate::runtime::GLOBAL_RUNTIME;
use once_cell::sync::Lazy;
use std::time::Instant;
use tokio::time::sleep;
use tokio::time::Duration;
use tracing::{info, error};
use crate::web_rtc::close::close;
use crate::api::get_session_id::get_session_id_status;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::web_rtc::off_line_time::get_off_line_time;
use super::reverse::{get_x_reverse, get_y_reverse};

// 必须持有手柄对象才可以获取事件
// GameController 本身不是 Send/Sync, 使用 static mut 是必要的
static mut CONTROLLER_MAP: Lazy<HashMap<u32, GameController>> = Lazy::new(|| HashMap::new());

pub fn handle_controller_event(shutdown: Arc<AtomicBool>) {
    info!("handle_controller_event 入口");
    let (x_reverse, y_reverse) = GLOBAL_RUNTIME.block_on(async {
        (get_x_reverse().await, get_y_reverse().await)
    });

    let offline_time = GLOBAL_RUNTIME.block_on(async {
        get_off_line_time().await
    });
    let offline_time = offline_time * 60;

    // 双重保险: 禁止 SDL 接管 SIGINT/SIGTERM, 否则 systemctl stop 会失效
    let _ = sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");

    let sdl_context = sdl2::init().expect("Failed to initialize SDL2");
    let controller_subsystem = sdl_context.game_controller().expect("Failed to get game controller subsystem");
    let mut event_pump = sdl_context.event_pump().expect("Failed to get SDL2 event pump");

    let last_event_time = Arc::new(std::sync::Mutex::new(Instant::now()));

    // 异步任务: 检测手柄离线自动关闭串流
    let time_for_async = last_event_time.clone();
    GLOBAL_RUNTIME.spawn(async move {
        loop {
            sleep(Duration::from_secs(1)).await;
            if get_session_id_status() {
                let elapsed = time_for_async.lock().expect("Mutex poisoned").elapsed();
                if elapsed > Duration::from_secs(offline_time) {
                    info!(minutes = offline_time / 60, "手柄长时间无事件, 结束串流");
                    close().await;
                }
            } else {
                *time_for_async.lock().expect("Mutex poisoned") = Instant::now();
            }
        }
    });

    loop {
        // 检查关闭标志
        if shutdown.load(Ordering::SeqCst) {
            info!("手柄事件监听线程收到关闭信号, 退出中...");
            break;
        }

        // 使用 wait_event_timeout 替代 poll_iter, 避免空转占满CPU
        // 超时100ms后检查 shutdown 标志
        let event = event_pump.wait_event_timeout(100);
        match event {
            Some(event) => {
                // 更新时间戳
                if let Ok(mut time) = last_event_time.lock() {
                    *time = Instant::now();
                }

                match event {
                    Event::ControllerDeviceAdded { which, .. } => {
                        let controller = controller_subsystem.open(which).expect("failed to open controller");
                        let id = controller.instance_id();
                        unsafe { CONTROLLER_MAP.insert(id, controller); }
                        let tx = channel::CONNECT_STATUS_CHANNEL.0.clone();
                        let _ = tx.send("controller connected".to_string());
                    }
                    Event::ControllerDeviceRemoved { which, .. } => {
                        unsafe { CONTROLLER_MAP.remove(&which); }
                        let tx = channel::CONNECT_STATUS_CHANNEL.0.clone();
                        let _ = tx.send("controller disconnected".to_string());
                    }
                    Event::ControllerAxisMotion { axis, value, .. } => {
                        let tx = channel::AXIS_CHANNEL.0.clone();
                        let message = match axis {
                            Axis::LeftX => {
                                if x_reverse {
                                    format!("leftx = {}", value.saturating_neg())
                                } else {
                                    format!("leftx = {}", value)
                                }
                            }
                            Axis::LeftY => {
                                if y_reverse {
                                    format!("lefty = {}", value.saturating_neg())
                                } else {
                                    format!("lefty = {}", value)
                                }
                            }
                            Axis::RightX => {
                                if x_reverse {
                                    format!("rightx = {}", value.saturating_neg())
                                } else {
                                    format!("rightx = {}", value)
                                }
                            }
                            Axis::RightY => {
                                if y_reverse {
                                    format!("righty = {}", value.saturating_neg())
                                } else {
                                    format!("righty = {}", value)
                                }
                            }
                            Axis::TriggerLeft => format!("triggerleft = {}", value),
                            Axis::TriggerRight => format!("triggerright = {}", value),
                        };
                        let _ = tx.send(message);
                    }
                    Event::ControllerButtonDown { button, .. } => {
                        let tx = channel::BUTTON_CHANNEL.0.clone();
                        let message = match button {
                            Button::A => "A = Down",
                            Button::X => "X = Down",
                            Button::B => "B = Down",
                            Button::Y => "Y = Down",
                            Button::LeftShoulder => "LeftShoulder = Down",
                            Button::RightShoulder => "RightShoulder = Down",
                            Button::LeftStick => "LeftStick = Down",
                            Button::RightStick => "RightStick = Down",
                            Button::DPadLeft => "DPadLeft = Down",
                            Button::DPadRight => "DPadRight = Down",
                            Button::DPadUp => "DPadUp = Down",
                            Button::DPadDown => "DPadDown = Down",
                            Button::Guide => "Guide = Down",
                            Button::Back => "Back = Down",
                            Button::Start => "Start = Down",
                            _ => "",
                        };
                        if !message.is_empty() {
                            let _ = tx.send(message.to_string());
                        }
                    }
                    Event::ControllerButtonUp { button, .. } => {
                        let tx = channel::BUTTON_CHANNEL.0.clone();
                        let message = match button {
                            Button::A => "A = Up",
                            Button::X => "X = Up",
                            Button::B => "B = Up",
                            Button::Y => "Y = Up",
                            Button::LeftShoulder => "LeftShoulder = Up",
                            Button::RightShoulder => "RightShoulder = Up",
                            Button::LeftStick => "LeftStick = Up",
                            Button::RightStick => "RightStick = Up",
                            Button::DPadLeft => "DPadLeft = Up",
                            Button::DPadRight => "DPadRight = Up",
                            Button::DPadUp => "DPadUp = Up",
                            Button::DPadDown => "DPadDown = Up",
                            Button::Guide => "Guide = Up",
                            Button::Back => "Back = Up",
                            Button::Start => "Start = Up",
                            _ => "",
                        };
                        if !message.is_empty() {
                            let _ = tx.send(message.to_string());
                        }
                    }
                    _ => {}
                }
            }
            None => {
                // 超时, 循环继续检查 shutdown 标志
            }
        }
    }
}

// 机身震动
pub fn controller_rumble(low_frequency_rumble: u16, high_frequency_rumble: u16, duration_ms: u32) {
    info!(low = low_frequency_rumble, high = high_frequency_rumble, duration_ms, "controller_rumble 入口");
    unsafe {
        for (_, controller) in CONTROLLER_MAP.iter_mut() {
            if controller.has_rumble() {
                let _ = controller.set_rumble(low_frequency_rumble, high_frequency_rumble, duration_ms);
            }
        }
    }
}

// 扳机震动
pub fn controller_rumble_trigger(left_rumble: u16, right_rumble: u16, duration_ms: u32) {
    info!(left = left_rumble, right = right_rumble, duration_ms, "controller_rumble_trigger 入口");
    unsafe {
        for (_, controller) in CONTROLLER_MAP.iter_mut() {
            if controller.has_rumble_triggers() {
                let _ = controller.set_rumble_triggers(left_rumble, right_rumble, duration_ms);
            }
        }
    }
}
