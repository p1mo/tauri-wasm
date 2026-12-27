---
title: Positioner
description: "Position is a u16 (TopLeft = 0 through Center = 8). Tray-relative positions exist only when the plugin is built with tray-icon, so they are not in this..."
sidebar:
  order: 18
---

`Position` is a `u16` (`TopLeft = 0` through `Center = 8`). Tray-relative positions exist only when the plugin is built with `tray-icon`, so they are not in this enum.

Import `tauri_wasm_rs::plugin::positioner`. Feature `positioner`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::positioner::{self, Position};

positioner::move_window(Position::Center).await?;
```

## Commands

- `plugin:positioner|move_window`
- `plugin:positioner|move_window_constrained`
- `plugin:positioner|set_tray_icon_state`

## Functions

### `move_window`

```rust
pub async fn move_window(position: Position) -> crate::Result<()>
```

### `move_window_constrained`

```rust
pub async fn move_window_constrained(position: Position) -> crate::Result<()>
```

### `set_tray_icon_state`

```rust
pub async fn set_tray_icon_state(position: &Value, size: &Value) -> crate::Result<()>
```

## Types

### `Position`

`#[repr(u16)]`

```rust
pub enum Position {
TopLeft = 0,
TopRight = 1,
BottomLeft = 2,
BottomRight = 3,
TopCenter = 4,
BottomCenter = 5,
LeftCenter = 6,
RightCenter = 7,
Center = 8,
}
```
