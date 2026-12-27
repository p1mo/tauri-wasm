//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde::Serialize;
use serde_json::Value;

use crate::ipc::Channel;

pub async fn register<F>(shortcuts: &[&str], mut handler: F) -> crate::Result<()>
where
    F: FnMut(Value) + 'static,
{
    let channel = Channel::new(move |event| handler(event))?;
    #[derive(Serialize)]
    struct Args<'a> {
        shortcuts: &'a [&'a str],
        handler: &'a str,
    }
    let result = crate::ipc::invoke_void(
        "plugin:global-shortcut|register",
        &Args {
            shortcuts,
            handler: channel.token(),
        },
    )
    .await;
    std::mem::forget(channel);
    result
}
pub async fn unregister(shortcuts: &[&str]) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        shortcuts: &'a [&'a str],
    }
    crate::ipc::invoke_void("plugin:global-shortcut|unregister", &Args { shortcuts }).await
}
pub async fn unregister_all() -> crate::Result<()> {
    crate::ipc::invoke_void(
        "plugin:global-shortcut|unregister_all",
        &serde_json::json!({}),
    )
    .await
}
pub async fn is_registered(shortcut: &str) -> crate::Result<bool> {
    #[derive(Serialize)]
    struct Args<'a> {
        shortcut: &'a str,
    }
    crate::ipc::invoke("plugin:global-shortcut|is_registered", &Args { shortcut }).await
}
