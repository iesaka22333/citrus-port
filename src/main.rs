// 发布构建在 Windows 上隐藏额外的控制台窗口（例如从文件管理器启动时）；
// 调试构建保留控制台以便查看日志。该属性在其他平台上被忽略。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use citrus_port::{MainWindow, app::App};

/// 程序入口：创建 Slint 主窗口，交给 `App` 完成回调注册与事件循环。
///
/// 这里刻意保持极薄——所有业务逻辑都在库中，便于测试。
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ui = MainWindow::new()?;
    App::run(ui)
}
