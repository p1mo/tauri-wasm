---
title: Webview window
description: "A window that hosts one webview. Derefs to Window."
sidebar:
  order: 11
---

A window that hosts one webview. Derefs to `Window`.

Import `tauri_wasm_rs::api::webview_window`. Feature `webview-window`. Linux, macOS, Windows. End-to-end: not called.

```rust
use tauri_wasm_rs::api::webview_window::WebviewWindow;

let window = WebviewWindow::get_current()?;
window.set_title("tauri-wasm").await?;
```

## Commands

- `plugin:webview|create_webview_window`

## Functions

### `WebviewWindow::from_label`

```rust
pub fn from_label(label: impl Into<String>) -> Self
```

### `WebviewWindow::get_current`

```rust
pub fn get_current() -> crate::Result<Self>
```

### `WebviewWindow::get_all`

```rust
pub async fn get_all() -> crate::Result<Vec<Self>>
```

### `WebviewWindow::get_by_label`

```rust
pub async fn get_by_label(label: impl AsRef<str>) -> crate::Result<Option<Self>>
```

### `WebviewWindow::create`

```rust
pub async fn create( label: impl Into<String>, window: WindowOptions, webview: WebviewWindowConfig, ) -> crate::Result<Self>
```

### `WebviewWindow::webview`

```rust
pub fn webview(&self) -> super::webview::Webview
```

### `current_webview_window`

```rust
pub fn current_webview_window() -> crate::Result<WebviewWindow>
```

## Types

### `WebviewWindowConfig`

Extra webview fields merged into `plugin:webview|create_webview_window`.

```rust
pub struct WebviewWindowConfig {
#[serde(skip_serializing_if = "Option::is_none")]
pub url: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub drag_drop_enabled: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub accept_first_mouse: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub user_agent: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub incognito: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub proxy_url: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub zoom_hotkeys_enabled: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub use_https_scheme: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub devtools: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub background_color: Option<Color>,
#[serde(skip_serializing_if = "Option::is_none")]
pub background_throttling: Option<BackgroundThrottlingPolicy>,
#[serde(skip_serializing_if = "Option::is_none")]
pub javascript_disabled: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub allow_link_preview: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub disable_input_accessory_view: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub data_directory: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub profile_identifier: Option<[u8; 16]>,
#[serde(skip_serializing_if = "Option::is_none")]
pub scroll_bar_style: Option<ScrollBarStyle>,
#[serde(skip_serializing_if = "Option::is_none")]
pub general_autofill_enabled: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub on_new_window: Option<NewWindowAction>,
}
```

### `WebviewWindow`

```rust
pub struct WebviewWindow {
window: Window,
}
```
