use signals2::Signal;
use std::sync::LazyLock;

pub struct EventBus {
    pub 测试信号: Signal<(i64,)>,
    pub 时间条缩放比例: Signal<(f32,)>,
    pub 显示弹窗: Signal<(String, String)>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            测试信号: Signal::new(),

            时间条缩放比例: Signal::new(),
            显示弹窗: Signal::new(),
        }
    }
}

pub static EVENT_BUS: LazyLock<EventBus> = LazyLock::new(EventBus::new);
