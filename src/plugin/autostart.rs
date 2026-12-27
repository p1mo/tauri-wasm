//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

pub async fn is_enabled() -> crate::Result<bool> {
    crate::ipc::invoke_args("plugin:autostart|is_enabled").await
}
pub async fn enable() -> crate::Result<()> {
    crate::ipc::invoke_unit("plugin:autostart|enable").await
}
pub async fn disable() -> crate::Result<()> {
    crate::ipc::invoke_unit("plugin:autostart|disable").await
}
