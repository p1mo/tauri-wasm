//! Pure Rust bindings. Commands match the Tauri v2 plugin guest API
//! (plugins-workspace `v2`, Tauri 2.13). No JavaScript is bundled.

use serde::Serialize;

pub async fn write_text(text: &str, label: Option<&str>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        text: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        label: Option<&'a str>,
    }
    crate::ipc::invoke_void("plugin:clipboard-manager|write_text", &Args { text, label }).await
}
pub async fn read_text() -> crate::Result<String> {
    crate::ipc::invoke_args("plugin:clipboard-manager|read_text").await
}
pub async fn write_image(rid: u32) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        image: u32,
    }
    crate::ipc::invoke_void("plugin:clipboard-manager|write_image", &Args { image: rid }).await
}
pub async fn read_image() -> crate::Result<u32> {
    let rid: f64 = crate::ipc::invoke_args("plugin:clipboard-manager|read_image").await?;
    Ok(rid as u32)
}
pub async fn write_html(html: &str, alt_text: Option<&str>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        html: &'a str,
        #[serde(rename = "altText", skip_serializing_if = "Option::is_none")]
        alt_text: Option<&'a str>,
    }
    crate::ipc::invoke_void(
        "plugin:clipboard-manager|write_html",
        &Args { html, alt_text },
    )
    .await
}
pub async fn clear() -> crate::Result<()> {
    crate::ipc::invoke_unit("plugin:clipboard-manager|clear").await
}
pub async fn write_secret(text: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        text: &'a str,
    }
    crate::ipc::invoke_void("plugin:clipboard-manager|write_secret", &Args { text }).await
}
