---
title: Menu and tray
description: Native menus, the app menu, and tray icons.
sidebar:
  order: 5
---

Features: `menu` (enables `image`), `tray` (enables `menu` and `image`).

## Menu

Items are `(rid, kind)` pairs. Kinds are `Menu`, `Submenu`, `MenuItem`, `Predefined`, `Check`, and `Icon`.

```rust
use tauri_wasm_rs::api::menu::{MenuItem, MenuItemOptions, MenuOptions};

let open = MenuItem::menu_item(&MenuItemOptions {
    text: "Open".into(),
    id: None,
    enabled: Some(true),
    accelerator: Some("CmdOrCtrl+O".into()),
}).await?;

let menu = MenuItem::menu(&MenuOptions { id: None, items: None }).await?;
menu.append(&open).await?;
menu.set_as_app_menu().await?;
menu.popup(Some("main"), Some((12.0, 8.0))).await?;
```

`MenuItemOptions` and `MenuOptions` do not implement `Default` in every field set — construct the fields you need. `set_as_app_menu` and `set_as_window_menu` return the previous menu, if there was one. `set_as_windows_menu_for_nsapp` and `set_as_help_menu_for_nsapp` are the macOS `NSApp` hooks.

Creating an item registers a channel for click events and keeps that channel alive for the life of the item. `close` drops the resource.

## Tray

```rust
use tauri_wasm_rs::api::tray::{TrayIcon, TrayIconOptions};

let tray = TrayIcon::new(TrayIconOptions {
    tooltip: Some("Demo".into()),
    menu: Some(menu.as_ref()),
    ..TrayIconOptions::default()
}).await?;

tray.set_visible(true).await?;
```

`with_action` receives `TrayIconEvent` (`Click`, `DoubleClick`, `Enter`, `Move`, `Leave`). `get_by_id` returns `None` when the id is not in the tray. `set_icon` takes an image resource id. `set_icon_as_template` is the macOS template-image flag.
