//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde::Serialize;
use serde_json::Value;

pub async fn save_window_state(flags: &Value) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        flags: &'a Value,
    }
    crate::ipc::invoke_void("plugin:window-state|save_window_state", &Args { flags }).await
}
pub async fn restore_state(label: &str, flags: &Value) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        label: &'a str,
        flags: &'a Value,
    }
    crate::ipc::invoke_void("plugin:window-state|restore_state", &Args { label, flags }).await
}
pub async fn restore_state_current(flags: &Value) -> crate::Result<()> {
    let label = crate::ipc::current_window_label()?;
    restore_state(&label, flags).await
}
pub async fn filename() -> crate::Result<String> {
    crate::ipc::invoke_args("plugin:window-state|filename").await
}
