//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde::Serialize;

pub async fn exit(code: i32) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        code: i32,
    }
    crate::ipc::invoke_void("plugin:process|exit", &Args { code }).await
}
pub async fn relaunch() -> crate::Result<()> {
    crate::ipc::invoke_unit("plugin:process|restart").await
}
