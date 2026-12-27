//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde::Serialize;
use serde_json::Value;

pub async fn vibrate(duration: u64) -> crate::Result<Value> {
    #[derive(Serialize)]
    struct Args {
        duration: u64,
    }
    crate::ipc::invoke("plugin:haptics|vibrate", &Args { duration }).await
}
pub async fn impact_feedback(style: &str) -> crate::Result<Value> {
    #[derive(Serialize)]
    struct Args<'a> {
        style: &'a str,
    }
    crate::ipc::invoke("plugin:haptics|impact_feedback", &Args { style }).await
}
pub async fn notification_feedback(kind: &str) -> crate::Result<Value> {
    #[derive(Serialize)]
    struct Args<'a> {
        r#type: &'a str,
    }
    crate::ipc::invoke(
        "plugin:haptics|notification_feedback",
        &Args { r#type: kind },
    )
    .await
}
pub async fn selection_feedback() -> crate::Result<Value> {
    crate::ipc::invoke_args("plugin:haptics|selection_feedback").await
}
