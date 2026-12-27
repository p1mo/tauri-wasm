//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde_json::Value;

pub async fn get_matches() -> crate::Result<Value> {
    crate::ipc::invoke_args("plugin:cli|cli_matches").await
}
