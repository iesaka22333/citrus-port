//! CitrusPort 共享库。
//!
//! 把实现放在库中而不是 `main.rs`，是为了让桌面程序与回归治具（`tests/`）
//! 复用同一份代码：
//! - [`serial`]：跨平台串口后端、配置、事件与编解码。
//! - [`app`]：Slint UI 与后端之间的桥接层、发送请求与日志状态。
//!
//! Slint 组件也在库中生成（见下方 [`slint::include_modules`]），
//! 二进制入口只负责创建 `MainWindow` 并调用 [`app::App::run`]。

pub mod app;
pub mod serial;

// 由 `build.rs` 编译 `ui/app-window.slint` 后生成的组件（MainWindow、PortOption 等）
// 通过这个宏引入当前 crate，供 `app` 模块与二进制入口使用。
slint::include_modules!();
