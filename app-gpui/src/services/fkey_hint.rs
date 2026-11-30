//! 搜索框与演奏对话框中的快捷键文案。
//!
//! 平台判断集中在 `clx_core::fkey_hint`，GPUI 与 Tauri 两端共用同一实现。

/// 组合键提示中 F1 的写法，如 `"fn+F1"` 或 `"F1"`。
pub fn f1_label() -> String {
    clx_core::fkey_hint::fkey_label("F1")
}

/// 组合键提示中 F2 的写法。
pub fn f2_label() -> String {
    clx_core::fkey_hint::fkey_label("F2")
}

/// 「停止演奏」提示，如 `按 fn+F2 可停止`。
pub fn stop_script_hint() -> String {
    clx_core::fkey_hint::stop_script_hint()
}
