---
title: Webview
description: "The webview inside a window."
sidebar:
  order: 10
---

The webview inside a window.

Import `tauri_wasm_rs::api::webview`. Feature `webview`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::api::webview::Webview;

let webview = Webview::get_current()?;
let _ = (webview.label, webview.window_label);
```

## Commands

- `plugin:webview|create_webview`
- `plugin:webview|webview_close`
- `plugin:webview|set_webview_size`
- `plugin:webview|set_webview_position`
- `plugin:webview|set_webview_focus`
- `plugin:webview|set_webview_auto_resize`
- `plugin:webview|webview_hide`
- `plugin:webview|webview_show`
- `plugin:webview|set_webview_zoom`
- `plugin:webview|reparent`
- `plugin:webview|clear_all_browsing_data`
- `plugin:webview|set_webview_background_color`

## Functions

### `WebviewOptions::new`

```rust
pub fn new(label: impl Into<String>, x: f64, y: f64, width: f64, height: f64) -> Self
```

### `Webview::from_label`

```rust
pub fn from_label(label: impl Into<String>, window_label: impl Into<String>) -> Self
```

### `Webview::get_current`

```rust
pub fn get_current() -> crate::Result<Self>
```

### `Webview::window`

```rust
pub fn window(&self) -> Window
```

### `Webview::create`

```rust
pub async fn create(window: &Window, mut options: WebviewOptions) -> crate::Result<Self>
```

### `Webview::listen`

```rust
pub async fn listen<T, F>(&self, event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten> where T: serde::de::DeserializeOwned + 'static, F: FnMut(event::Event<T>) + 'static,
```

### `Webview::close`

```rust
pub async fn close(&self) -> crate::Result<()>
```

### `Webview::set_size`

```rust
pub async fn set_size(&self, value: impl Into<Size>) -> crate::Result<()>
```

### `Webview::set_position`

```rust
pub async fn set_position(&self, value: impl Into<Position>) -> crate::Result<()>
```

### `Webview::set_focus`

```rust
pub async fn set_focus(&self) -> crate::Result<()>
```

### `Webview::set_auto_resize`

```rust
pub async fn set_auto_resize(&self, value: bool) -> crate::Result<()>
```

### `Webview::hide`

```rust
pub async fn hide(&self) -> crate::Result<()>
```

### `Webview::show`

```rust
pub async fn show(&self) -> crate::Result<()>
```

### `Webview::set_zoom`

```rust
pub async fn set_zoom(&self, value: f64) -> crate::Result<()>
```

### `Webview::reparent`

```rust
pub async fn reparent(&self, window: impl AsRef<str>) -> crate::Result<()>
```

### `Webview::clear_all_browsing_data`

```rust
pub async fn clear_all_browsing_data() -> crate::Result<()>
```

### `Webview::set_background_color`

```rust
pub async fn set_background_color(&self, value: Option<&Color>) -> crate::Result<()>
```

### `Webview::on_drag_drop`

```rust
pub async fn on_drag_drop<F>(&self, handler: F) -> crate::Result<DragUnlisten> where F: FnMut(window::DragDrop) + 'static,
```

### `current_webview`

```rust
pub fn current_webview() -> crate::Result<Webview>
```

## Types

### `WebviewOptions`

```rust
pub struct WebviewOptions {
pub x: f64,
pub y: f64,
pub width: f64,
pub height: f64,
pub label: String,
#[serde(skip_serializing_if = "Option::is_none")]
pub url: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub transparent: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub focus: Option<bool>,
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
/// `"allow"` or `"deny"` for `onNewWindow`.
#[serde(skip_serializing_if = "Option::is_none")]
pub on_new_window: Option<NewWindowAction>,
}
```

### `NewWindowAction`

```rust
pub struct NewWindowAction {
pub action: String,
}
```

### `Webview`

```rust
pub struct Webview {
pub label: String,
pub window_label: String,
}
```
