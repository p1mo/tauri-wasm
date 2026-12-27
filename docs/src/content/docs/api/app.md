---
title: App
description: "Application name, version, identifier, theme, and exit."
sidebar:
  order: 1
---

Application name, version, identifier, theme, and exit.

Import `tauri_wasm_rs::api::app`. Feature `app`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::api::app::{get_name, get_version};
use tauri_wasm_rs::Theme;

let name = get_name().await?;
let version = get_version().await?; // semver::Version
tauri_wasm_rs::api::app::set_theme(Some(Theme::Dark)).await?;
let _ = (name, version);
```

## Commands

- `plugin:app|version`
- `plugin:app|name`
- `plugin:app|tauri_version`
- `plugin:app|identifier`
- `plugin:app|app_show`
- `plugin:app|app_hide`
- `plugin:app|fetch_data_store_identifiers`
- `plugin:app|remove_data_store`
- `plugin:app|fetch_profile_identifiers`
- `plugin:app|remove_profile`
- `plugin:app|default_window_icon`
- `plugin:app|set_app_theme`
- `plugin:app|set_dock_visibility`
- `plugin:app|bundle_type`
- `plugin:app|supports_multiple_windows`
- `plugin:app|exit`

## Functions

### `get_version`

```rust
pub async fn get_version() -> crate::Result<Version>
```

### `get_name`

```rust
pub async fn get_name() -> crate::Result<String>
```

### `get_tauri_version`

```rust
pub async fn get_tauri_version() -> crate::Result<Version>
```

### `get_identifier`

```rust
pub async fn get_identifier() -> crate::Result<String>
```

### `show`

```rust
pub async fn show() -> crate::Result<()>
```

### `hide`

```rust
pub async fn hide() -> crate::Result<()>
```

### `fetch_data_store_identifiers`

```rust
pub async fn fetch_data_store_identifiers() -> crate::Result<Vec<ProfileIdentifier>>
```

### `remove_data_store`

```rust
pub async fn remove_data_store(uuid: ProfileIdentifier) -> crate::Result<()>
```

### `fetch_profile_identifiers`

Browsing-data profiles. Replaces [`fetch_data_store_identifiers`] on Tauri 2.13 and adds Windows.

```rust
pub async fn fetch_profile_identifiers() -> crate::Result<Vec<ProfileIdentifier>>
```

### `remove_profile`

```rust
pub async fn remove_profile(profile_identifier: ProfileIdentifier) -> crate::Result<()>
```

### `default_window_icon`

```rust
pub async fn default_window_icon() -> crate::Result<Option<crate::api::image::Image>>
```

### `set_theme`

`None` follows the system theme.

```rust
pub async fn set_theme(theme: Option<Theme>) -> crate::Result<()>
```

### `set_dock_visibility`

```rust
pub async fn set_dock_visibility(visible: bool) -> crate::Result<()>
```

### `get_bundle_type`

```rust
pub async fn get_bundle_type() -> crate::Result<BundleType>
```

### `on_back_button_press`

```rust
pub async fn on_back_button_press<F>( handler: F, ) -> crate::Result<PluginListener<OnBackButtonPressPayload>> where F: FnMut(OnBackButtonPressPayload) + 'static,
```

### `supports_multiple_windows`

```rust
pub async fn supports_multiple_windows() -> crate::Result<bool>
```

### `exit`

Exit the app. On Android the activity is finished and `code` is ignored.

```rust
pub async fn exit(code: i32) -> crate::Result<()>
```

## Types

### `ProfileIdentifier = [u8`

16-byte browsing-data profile identifier (macOS, iOS, Windows).

```rust
pub type ProfileIdentifier = [u8; 16];
```

### `BundleType`

Application bundle type. `Pacman` was added in Tauri 2.7.

```rust
pub enum BundleType {
Nsis,
Msi,
Deb,
Rpm,
Appimage,
Pacman,
App,
}
```

### `OnBackButtonPressPayload`

```rust
pub struct OnBackButtonPressPayload {
pub can_go_back: bool,
}
```
