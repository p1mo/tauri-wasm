//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde::Serialize;
use serde_json::Value;

pub async fn move_window(position: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        position: &'a str,
    }
    crate::ipc::invoke_void("plugin:positioner|move_window", &Args { position }).await
}
pub async fn move_window_constrained(position: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        position: &'a str,
    }
    crate::ipc::invoke_void(
        "plugin:positioner|move_window_constrained",
        &Args { position },
    )
    .await
}
pub async fn set_tray_icon_state(position: &Value, size: &Value) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        position: &'a Value,
        size: &'a Value,
    }
    crate::ipc::invoke_void(
        "plugin:positioner|set_tray_icon_state",
        &Args { position, size },
    )
    .await
}
