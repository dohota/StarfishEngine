pub use starfish_we::*;

pub use starfish_std::app_entry;
pub mod input_bridge;
#[cfg(not(target_arch = "wasm32"))]
pub use starfish_std::app::block_on;

// Starfish 已经提供统一的异步应用入口和桌面阻塞式驱动，不需要你另外实现异步运行时
// 未来这个模块可以增加窗口管理、输入映射、剪贴板、鼠标捕获等功能
