---
title: Window and webview
description: Create windows, read monitors, and host child webviews.
sidebar:
  order: 2
---

Features: `window`, `webview`, `webview-window`. `window` and `webview` enable `dpi` and `event`.

## Windows

`Window::get_current()` reads `metadata.currentWindow.label`. `Window::create` calls `plugin:window|create` and then emits `tauri://created` locally, so you can `listen` for that name without a round trip.

```rust
use tauri_wasm_rs::api::dpi::LogicalSize;
use tauri_wasm_rs::api::window::{Window, WindowOptions};

let window = Window::create("main", WindowOptions {
    title: Some("Demo".into()),
    width: Some(960.0),
    height: Some(600.0),
    ..WindowOptions::default()
}).await?;

window.set_size(LogicalSize::new(960.0, 600.0)).await?;
let scale = window.scale_factor().await?;
```

Sizes and positions serialize the way Tauri's IPC layer expects:

```json
{ "Logical": { "width": 960, "height": 600 } }
```

`PhysicalSize::round` and `LogicalPosition::round` use the same half-away-from-zero rule as Tauri 2.13.

Getters (`scale_factor`, `inner_position`, `is_fullscreen`, `title`, `theme`, …) and setters (`set_title`, `maximize`, `start_dragging`, `set_progress_bar`, `set_effects`, …) are one command each, named `plugin:window|<method>` with the window `label`.

Monitors:

| Function | Command |
| --- | --- |
| `current_monitor` | `plugin:window\|current_monitor` |
| `primary_monitor` | `plugin:window\|primary_monitor` |
| `monitor_from_point` | `plugin:window\|monitor_from_point` |
| `available_monitors` | `plugin:window\|available_monitors` |
| `cursor_position` | `plugin:window\|cursor_position` |

`on_resized`, `on_moved`, `on_close_requested`, `on_scale_changed`, `on_theme_changed`, `on_focus_changed`, and `on_drag_drop` listen for the built-in `tauri://*` events. `CloseRequested::prevent_default` stops the close.

## Webviews

Creating a child webview needs Tauri's `unstable` feature on the host app.

```rust
use tauri_wasm_rs::api::webview::{Webview, WebviewOptions};

let view = Webview::create(
    &window,
    WebviewOptions::new("side", 0.0, 0.0, 320.0, 240.0),
).await?;
view.set_zoom(1.25).await?;
```

`Webview::clear_all_browsing_data` is global (`plugin:webview|clear_all_browsing_data`). `reparent` moves the webview onto another window.

## Webview windows

`WebviewWindow` is what most apps create: one window, one webview. It derefs to `Window`, so every window method is available.

```rust
use tauri_wasm_rs::api::webview_window::{WebviewWindow, WebviewWindowConfig};
use tauri_wasm_rs::api::window::WindowOptions;

let app = WebviewWindow::create(
    "main",
    WindowOptions::default(),
    WebviewWindowConfig {
        url: Some("index.html".into()),
        ..WebviewWindowConfig::default()
    },
).await?;
```

That calls `plugin:webview|create_webview_window` with the window options and the webview fields flattened into one object.
