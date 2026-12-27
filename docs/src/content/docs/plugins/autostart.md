---
title: Autostart
description: "Launch at login. The end-to-end app only asks is_enabled."
sidebar:
  order: 1
---

Launch at login. The end-to-end app only asks `is_enabled`.

Import `tauri_wasm_rs::plugin::autostart`. Feature `autostart`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
let on = tauri_wasm_rs::plugin::autostart::is_enabled().await?;
```

## Commands

- `plugin:autostart|is_enabled`
- `plugin:autostart|enable`
- `plugin:autostart|disable`

## Functions

### `is_enabled`

```rust
pub async fn is_enabled() -> crate::Result<bool>
```

### `enable`

```rust
pub async fn enable() -> crate::Result<()>
```

### `disable`

```rust
pub async fn disable() -> crate::Result<()>
```
