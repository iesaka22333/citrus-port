// ============================================================================
// 事件与命令定义：串口后端与 App 层之间的通信协议。
//
// 这里只定义「数据契约」，不含任何 I/O、编码、UI 逻辑。
// Command 用于 App -> worker，Event 用于 worker -> App。
// ============================================================================

use std::fmt;

use crate::serial::config::SerialConfig;

/// 发送给串口 worker 线程的命令。
///
/// 由 [`crate::serial::manager::SerialManager`] 通过 crossbeam channel 非阻塞投递，
/// worker 在自己的循环中串行处理，因此命令之间天然互斥。
pub enum Command {
    /// 打开指定配置的串口
    Open(SerialConfig),
    /// 关闭当前串口
    Close,
    /// 发送原始字节
    Send(Vec<u8>),
    /// 设置 RTS 电平（true = 有效）
    SetRts(bool),
    /// 设置 Break 状态（true = 发送 Break）
    SetBreak(bool),
    /// 终止 worker 线程
    Shutdown,
}

/// worker 线程发回给 App 的事件。
///
/// 事件只在 worker 中产生，App 通过事件泵线程转到 UI 线程消费；
/// `Debug/Clone` 便于测试与日志输出。
#[derive(Debug, Clone)]
pub enum Event {
    /// 串口已成功打开
    Connected,
    /// 串口已关闭 / 断开
    Disconnected,
    /// 收到数据（已按批处理聚合，为原始 bytes）
    Received(Vec<u8>),
    /// 数据已成功写入串口（写入成功后才发出，原始 bytes）
    Sent(Vec<u8>),
    /// 错误信息（同时携带中文和英文文本，由 App 层按当前语言选择）
    Error(LocalizedMessage),
    /// 可用端口列表发生变化（与「枚举失败」严格区分）
    PortsChanged(Vec<PortInfo>),
    /// 端口枚举失败（区别于"真的没有端口"）
    PortEnumerationError(LocalizedMessage),
    /// CTS 输入状态发生变化（由 worker 周期读取）
    CtsState(bool),
}

/// 预生成的双语消息，避免 worker 线程依赖 UI 语言状态。
///
/// worker 与 UI 线程共享语言状态需要额外同步，因此这里在产生消息时就
/// 同时准备好中英文本，由 UI 侧按当前语言挑选。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizedMessage {
    /// 中文文本。
    pub zh: String,
    /// 英文文本。
    pub en: String,
}

impl LocalizedMessage {
    /// 构造双语消息；两个参数都接受 `String` 或 `&str` 等可转换类型。
    pub fn new(zh: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            zh: zh.into(),
            en: en.into(),
        }
    }

    /// 按 UI 语言选择文本；未知语言回退到中文。
    pub fn text(&self, lang: &str) -> &str {
        if lang == "en" { &self.en } else { &self.zh }
    }
}

/// `Display` 固定输出中文，主要用于日志与非 UI 场景；
/// 面向界面展示时应调用 `text(lang)` 以遵循用户语言。
impl fmt::Display for LocalizedMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.zh)
    }
}

/// 端口信息：区分实际端口名与用于 UI 显示的文本。
///
/// `PartialEq` 用于轮询线程判断端口列表是否变化，避免无意义的事件刷新。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortInfo {
    /// 实际端口名，如 "COM3"
    pub name: String,
    /// 用于 UI 显示的文本，如 "COM3 — USB-SERIAL CH340"
    pub display: String,
}
