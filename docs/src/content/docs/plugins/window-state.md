---
title: Window state
description: "Save and restore window geometry. Flags are the plugin's JSON values (size, position, maximized, and the rest). The end-to-end app reads filename."
sidebar:
  order: 27
---

Save and restore window geometry. Flags are the plugin's JSON values (`size`, `position`, `maximized`, and the rest). The end-to-end app reads `filename`.

Import `tauri_wasm_rs::plugin::window_state`. Feature `window-state`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
let file = tauri_wasm_rs::plugin::window_state::filename().await?;
```

## Commands

- `plugin:window-state|save_window_state`
- `plugin:window-state|restore_state`
- `plugin:window-state|filename`

## Functions

### `save_window_state`

```rust
pub async fn save_window_state(flags: &Value) -> crate::Result<()>
```

### `restore_state`

```rust
pub async fn restore_state(label: &str, flags: &Value) -> crate::Result<()>
```

### `restore_state_current`

```rust
pub async fn restore_state_current(flags: &Value) -> crate::Result<()>
```

### `filename`

```rust
pub async fn filename() -> crate::Result<String>
```
