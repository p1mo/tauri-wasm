//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde_json::Value;

pub async fn scan(options: Option<&Value>) -> crate::Result<Value> {
    let options = options
        .cloned()
        .unwrap_or_else(|| Value::Object(Default::default()));
    crate::ipc::invoke("plugin:barcode-scanner|scan", &options).await
}
pub async fn cancel() -> crate::Result<()> {
    crate::ipc::invoke_unit("plugin:barcode-scanner|cancel").await
}
pub async fn check_permissions() -> crate::Result<Value> {
    crate::ipc::check_permissions("barcode-scanner").await
}
pub async fn request_permissions() -> crate::Result<Value> {
    crate::ipc::request_permissions("barcode-scanner").await
}
pub async fn open_app_settings() -> crate::Result<()> {
    crate::ipc::invoke_unit("plugin:barcode-scanner|open_app_settings").await
}
