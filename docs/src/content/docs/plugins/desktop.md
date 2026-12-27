---
title: Desktop plugins
description: Autostart, shortcuts, positioner, window state, CLI, process, OS, and logging.
---

## Autostart

`is_enabled`, `enable`, `disable`. The plugin has to be configured with the app's launch args.

## Global shortcut

```rust
use tauri_wasm_rs::plugin::global_shortcut;

global_shortcut::register(&["CmdOrCtrl+K"], |event| {
    let _ = event;
}).await?;
```

`is_registered`, `unregister`, and `unregister_all` match the plugin. The handler channel is kept for the process lifetime.

## Positioner

`move_window("TopRight")` and `move_window_constrained("TrayCenter")` take the position name the plugin expects. `set_tray_icon_state` passes the tray rectangle through as JSON.

## Window state

```rust
use serde_json::json;
use tauri_wasm_rs::plugin::window_state;

window_state::save_window_state(&json!(["size", "position"])).await?;
window_state::restore_state("main", &json!(["size"])).await?;
window_state::restore_state_current(&json!(["position"])).await?;
let file = window_state::filename().await?;
```

Flags are the plugin's state-flag values (`size`, `position`, `maximized`, and the rest). This crate forwards them as JSON instead of re-encoding the enum.

## CLI

`cli::get_matches()` returns the parsed `plugin:cli|cli_matches` value.

## Process

`process::exit(0)` and `process::relaunch()`. Relaunch is `plugin:process|restart`.

## OS

`platform`, `version`, `family`, `os_type`, `arch`, `exe_extension`, and `eol` are synchronous. They read `__TAURI_OS_PLUGIN_INTERNALS__`, which the OS plugin injects. `locale` and `hostname` are real commands (`plugin:os|locale`, `plugin:os|hostname`).

## Log

```rust
use tauri_wasm_rs::plugin::log::{self, LogOptions};

log::info("ready", &LogOptions::default()).await?;
let _unlisten = log::attach_logger(|record| {
    let _ = record.message;
}).await?;
```

Levels are the numeric values the Rust plugin deserializes: `Trace = 1` … `Error = 5`. `attach_logger` listens for `log://log`. `LogOptions` can set `file`, `line`, and `key_values`.
