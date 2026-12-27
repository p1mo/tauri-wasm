---
title: App
description: Application name, version, theme, profiles, and exit.
sidebar:
  order: 1
---

Feature: `app` (also enables `image` and `semver`).

| Function | Command |
| --- | --- |
| `get_name` | `plugin:app\|name` |
| `get_version` | `plugin:app\|version` → `semver::Version` |
| `get_tauri_version` | `plugin:app\|tauri_version` |
| `get_identifier` | `plugin:app\|identifier` |
| `get_bundle_type` | `plugin:app\|bundle_type` |
| `show` / `hide` | `plugin:app\|app_show`, `app_hide` |
| `set_theme` | `plugin:app\|set_app_theme` |
| `set_dock_visibility` | `plugin:app\|set_dock_visibility` |
| `supports_multiple_windows` | `plugin:app\|supports_multiple_windows` |
| `default_window_icon` | `plugin:app\|default_window_icon` |
| `fetch_profile_identifiers` / `remove_profile` | macOS, iOS, Windows profile ids |
| `fetch_data_store_identifiers` / `remove_data_store` | browsing-data stores |
| `exit` | `plugin:app\|exit`. Android finishes the activity and ignores the code. |
| `on_back_button_press` | plugin listener `app` / `back-button` |

`BundleType` is `nsis`, `msi`, `deb`, `rpm`, `appimage`, `pacman`, or `app`. `Pacman` was added in Tauri 2.7.

```rust
use tauri_wasm_rs::api::app;
use tauri_wasm_rs::Theme;

let version = app::get_version().await?;
app::set_theme(Some(Theme::Dark)).await?;
```

Profile identifiers are `[u8; 16]`.
