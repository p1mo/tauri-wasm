---
title: Tray
description: "System tray icons. Needs a desktop session, so the end-to-end app records a failure instead of failing the run."
sidebar:
  order: 9
---

System tray icons. Needs a desktop session, so the end-to-end app records a failure instead of failing the run.

Import `tauri_wasm_rs::api::tray`. Feature `tray`. Linux, macOS, Windows. End-to-end: called, and a failure does not fail the run.

```rust
use tauri_wasm_rs::api::tray::{TrayIcon, TrayIconOptions};

let mut options = TrayIconOptions::default();
options.tooltip = Some("tauri-wasm".into());
let icon = TrayIcon::new(options).await?;
```

## Commands

- `plugin:tray|get_by_id`
- `plugin:tray|remove_by_id`
- `plugin:tray|new`
- `plugin:tray|set_icon`
- `plugin:tray|set_icon_templated`
- `plugin:tray|set_icon_with_as_template`
- `plugin:tray|set_native_icon`
- `plugin:tray|set_menu`
- `plugin:tray|set_tooltip`
- `plugin:tray|set_title`
- `plugin:tray|set_visible`
- `plugin:tray|set_temp_dir_path`
- `plugin:tray|set_icon_as_template`
- `plugin:tray|set_show_menu_on_left_click`
- `plugin:tray|set_show_menu_on_right_click`
- `plugin:tray|show_menu`

## Functions

### `TrayIcon::rid`

```rust
pub fn rid(&self) -> u32
```

### `TrayIcon::get_by_id`

```rust
pub async fn get_by_id(id: impl Into<String>) -> crate::Result<Option<Self>>
```

### `TrayIcon::remove_by_id`

```rust
pub async fn remove_by_id(id: impl AsRef<str>) -> crate::Result<()>
```

### `TrayIcon::new`

```rust
pub async fn new(options: TrayIconOptions) -> crate::Result<Self>
```

### `TrayIcon::with_action`

```rust
pub async fn with_action<F>(options: TrayIconOptions, mut action: F) -> crate::Result<Self> where F: FnMut(TrayIconEvent) + 'static,
```

### `TrayIcon::set_icon`

```rust
pub async fn set_icon(&self, icon: Option<u32>) -> crate::Result<()>
```

### `TrayIcon::set_icon_templated`

Sets a template icon. macOS recolors it for the menu bar. Tauri 2.13.

```rust
pub async fn set_icon_templated(&self, icon: Option<u32>) -> crate::Result<()>
```

### `TrayIcon::set_icon_with_as_template`

Sets the icon and its template flag together. macOS only. Deprecated upstream in favor of [`Self::set_icon_templated`].

```rust
pub async fn set_icon_with_as_template( &self, icon: Option<u32>, as_template: bool, ) -> crate::Result<()>
```

### `TrayIcon::set_native_icon`

```rust
pub async fn set_native_icon(&self, icon: impl AsRef<str>) -> crate::Result<()>
```

### `TrayIcon::set_menu`

```rust
pub async fn set_menu(&self, menu: Option<MenuRef>) -> crate::Result<()>
```

### `TrayIcon::set_tooltip`

```rust
pub async fn set_tooltip(&self, tooltip: Option<&str>) -> crate::Result<()>
```

### `TrayIcon::set_title`

```rust
pub async fn set_title(&self, title: Option<&str>) -> crate::Result<()>
```

### `TrayIcon::set_visible`

```rust
pub async fn set_visible(&self, visible: bool) -> crate::Result<()>
```

### `TrayIcon::set_temp_dir_path`

```rust
pub async fn set_temp_dir_path(&self, path: Option<&str>) -> crate::Result<()>
```

### `TrayIcon::set_icon_as_template`

```rust
pub async fn set_icon_as_template(&self, as_template: bool) -> crate::Result<()>
```

### `TrayIcon::set_show_menu_on_left_click`

```rust
pub async fn set_show_menu_on_left_click(&self, show: bool) -> crate::Result<()>
```

### `TrayIcon::set_show_menu_on_right_click`

```rust
pub async fn set_show_menu_on_right_click(&self, show: bool) -> crate::Result<()>
```

### `TrayIcon::show_menu`

```rust
pub async fn show_menu(&self) -> crate::Result<()>
```

### `TrayIcon::close`

```rust
pub async fn close(self) -> crate::Result<()>
```

## Types

### `TrayIconEvent`

```rust
pub enum TrayIconEvent {
Click {
#[serde(default)]
button: Option<String>,
#[serde(rename = "buttonState", alias = "button_state", default)]
button_state: Option<String>,
},
DoubleClick {
#[serde(default)]
button: Option<String>,
},
Enter,
Move,
Leave,
}
```

### `TrayIconOptions`

```rust
pub struct TrayIconOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub id: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub tooltip: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub title: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub icon: Option<u32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub menu: Option<MenuRef>,
#[serde(skip_serializing_if = "Option::is_none")]
pub show_menu_on_left_click: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub show_menu_on_right_click: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub icon_as_template: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub temp_dir_path: Option<String>,
}
```

### `TrayIcon`

```rust
pub struct TrayIcon {
resource: Resource,
pub id: String,
}
```
