//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde::Serialize;
use serde_json::Value;

pub async fn check_status() -> crate::Result<Value> {
    crate::ipc::invoke_args("plugin:biometric|status").await
}
pub async fn authenticate(reason: &str, options: Option<&Value>) -> crate::Result<Value> {
    #[derive(Serialize)]
    struct Args<'a> {
        reason: &'a str,
        #[serde(flatten, skip_serializing_if = "Option::is_none")]
        options: Option<&'a Value>,
    }
    crate::ipc::invoke("plugin:biometric|authenticate", &Args { reason, options }).await
}
pub async fn biometric_cipher(reason: &str, options: Option<&Value>) -> crate::Result<Value> {
    #[derive(Serialize)]
    struct Args<'a> {
        reason: &'a str,
        #[serde(flatten, skip_serializing_if = "Option::is_none")]
        options: Option<&'a Value>,
    }
    crate::ipc::invoke(
        "plugin:biometric|biometric_cipher",
        &Args { reason, options },
    )
    .await
}
