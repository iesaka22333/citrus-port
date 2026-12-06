//! CitrusPort 串口后端模块。
//!
//! 分层（自下而上）：
//! - [`config`]：把 UI 字符串选项转换为 `serialport` 配置；
//! - [`error`]：统一的 [`SerialError`] 错误类型与中英文本；
//! - [`event`]：App 与 worker 线程之间的 [`Command`]/[`Event`] 数据契约；
//! - [`encoder`] / [`decoder`]：文本与字节之间的编码/流式解码；
//! - [`format`]：HEX、换行、时间戳等纯数据转换；
//! - [`manager`]：唯一拥有 `SerialPort` 的 worker 线程与端口轮询线程。
//!
//! 本模块不做任何 Slint 依赖，可脱离 UI 单独测试。

pub mod config;
pub mod decoder;
pub mod encoder;
pub mod error;
pub mod event;
pub mod format;
pub mod manager;

// 常用类型在模块根部重导出，调用方无需关心具体子模块路径。
pub use config::SerialConfig;
pub use decoder::ReceiveDecoder;
pub use encoder::{Encoding, encode_text};
pub use error::SerialError;
pub use event::{Event, PortInfo};
pub use manager::{SerialManager, list_ports};
