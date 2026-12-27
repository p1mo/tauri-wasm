---
title: Menu
description: "Menu bars, items, submenus, and check items. Creating an item is the hard end-to-end check. Setting it on the window is soft."
sidebar:
  order: 6
---

Menu bars, items, submenus, and check items. Creating an item is the hard end-to-end check. Setting it on the window is soft.

Import `tauri_wasm_rs::api::menu`. Feature `menu`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::api::menu::{MenuItem, MenuItemOptions};

let item = MenuItem::menu_item(&MenuItemOptions {
    text: "File".into(),
    id: None,
    enabled: Some(true),
    accelerator: None,
}).await?;
let _ = item.text().await?;
```

## Commands

- `plugin:menu|new`
- `plugin:menu|text`
- `plugin:menu|set_text`
- `plugin:menu|is_enabled`
- `plugin:menu|set_enabled`
- `plugin:menu|set_accelerator`
- `plugin:menu|is_checked`
- `plugin:menu|set_checked`
- `plugin:menu|append`
- `plugin:menu|prepend`
- `plugin:menu|insert`
- `plugin:menu|remove`
- `plugin:menu|popup`
- `plugin:menu|set_as_app_menu`
- `plugin:menu|set_as_window_menu`
- `plugin:menu|set_as_windows_menu_for_nsapp`
- `plugin:menu|set_as_help_menu_for_nsapp`
- `plugin:menu|set_icon`

## Functions

### `MenuItem::from_parts`

```rust
pub fn from_parts(rid: u32, kind: &'static str, id: impl Into<String>) -> Self
```

### `MenuItem::rid`

```rust
pub fn rid(&self) -> u32
```

### `MenuItem::kind`

```rust
pub fn kind(&self) -> &'static str
```

### `MenuItem::id`

```rust
pub fn id(&self) -> &str
```

### `MenuItem::as_ref`

```rust
pub fn as_ref(&self) -> MenuRef
```

### `MenuItem::close`

```rust
pub async fn close(self) -> crate::Result<()>
```

### `MenuItem::text`

```rust
pub async fn text(&self) -> crate::Result<String>
```

### `MenuItem::set_text`

```rust
pub async fn set_text(&self, text: impl AsRef<str>) -> crate::Result<()>
```

### `MenuItem::is_enabled`

```rust
pub async fn is_enabled(&self) -> crate::Result<bool>
```

### `MenuItem::set_enabled`

```rust
pub async fn set_enabled(&self, enabled: bool) -> crate::Result<()>
```

### `MenuItem::set_accelerator`

```rust
pub async fn set_accelerator(&self, accelerator: Option<&str>) -> crate::Result<()>
```

### `MenuItem::menu_item`

```rust
pub async fn menu_item(options: &MenuItemOptions) -> crate::Result<Self>
```

### `MenuItem::check`

```rust
pub async fn check(options: &CheckMenuItemOptions) -> crate::Result<Self>
```

### `MenuItem::menu`

```rust
pub async fn menu(options: &MenuOptions) -> crate::Result<Self>
```

### `MenuItem::submenu`

```rust
pub async fn submenu(text: impl Into<String>, items: &[MenuRef]) -> crate::Result<Self>
```

### `MenuItem::is_checked`

```rust
pub async fn is_checked(&self) -> crate::Result<bool>
```

### `MenuItem::set_checked`

```rust
pub async fn set_checked(&self, checked: bool) -> crate::Result<()>
```

### `MenuItem::append`

```rust
pub async fn append(&self, item: &MenuItem) -> crate::Result<()>
```

### `MenuItem::prepend`

```rust
pub async fn prepend(&self, item: &MenuItem) -> crate::Result<()>
```

### `MenuItem::insert`

```rust
pub async fn insert(&self, item: &MenuItem, position: usize) -> crate::Result<()>
```

### `MenuItem::remove`

```rust
pub async fn remove(&self, item: &MenuItem) -> crate::Result<()>
```

### `MenuItem::popup`

```rust
pub async fn popup(&self, window: Option<&str>, at: Option<(f64, f64)>) -> crate::Result<()>
```

### `MenuItem::set_as_app_menu`

```rust
pub async fn set_as_app_menu(&self) -> crate::Result<Option<MenuItem>>
```

### `MenuItem::set_as_window_menu`

```rust
pub async fn set_as_window_menu( &self, window: Option<&str>, ) -> crate::Result<Option<MenuItem>>
```

### `MenuItem::set_as_windows_menu_for_nsapp`

macOS: use this submenu as the application Window menu.

```rust
pub async fn set_as_windows_menu_for_nsapp(&self) -> crate::Result<()>
```

### `MenuItem::set_as_help_menu_for_nsapp`

macOS: use this submenu as the application Help menu.

```rust
pub async fn set_as_help_menu_for_nsapp(&self) -> crate::Result<()>
```

### `MenuItem::set_icon`

```rust
pub async fn set_icon(&self, icon: u32) -> crate::Result<()>
```

## Types

### `MenuKind`

```rust
pub enum MenuKind {
Menu,
Submenu,
MenuItem,
Predefined,
Check,
Icon,
}
```

### `MenuRef`

Existing item passed to `append` / `new`: `[rid, kind]`.

```rust
pub struct MenuRef(pub u32, pub &'static str);
```

### `MenuItem`

```rust
pub struct MenuItem {
resource: Resource,
kind: &'static str,
id: String,
}
```

### `MenuItemOptions`

```rust
pub struct MenuItemOptions {
pub text: String,
#[serde(skip_serializing_if = "Option::is_none")]
pub id: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub enabled: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub accelerator: Option<String>,
}
```

### `CheckMenuItemOptions`

```rust
pub struct CheckMenuItemOptions {
pub text: String,
#[serde(skip_serializing_if = "Option::is_none")]
pub checked: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub enabled: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub id: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub accelerator: Option<String>,
}
```

### `MenuOptions`

```rust
pub struct MenuOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub id: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub items: Option<Vec<MenuRef>>,
}
```
