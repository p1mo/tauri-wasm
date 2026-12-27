---
title: Global shortcut
description: "System-wide shortcuts. The end-to-end app calls is_registered and does not register one."
sidebar:
  order: 10
---

System-wide shortcuts. The end-to-end app calls `is_registered` and does not register one.

Import `tauri_wasm_rs::plugin::global_shortcut`. Feature `global-shortcut`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
let on = tauri_wasm_rs::plugin::global_shortcut::is_registered("CommandOrControl+Shift+E").await?;
```

## Commands

- `plugin:global-shortcut|register`
- `plugin:global-shortcut|unregister`
- `plugin:global-shortcut|unregister_all`
- `plugin:global-shortcut|is_registered`

## Functions

### `register`

```rust
pub async fn register<F>(shortcuts: &[&str], mut handler: F) -> crate::Result<()> where F: FnMut(Value) + 'static,
```

### `unregister`

```rust
pub async fn unregister(shortcuts: &[&str]) -> crate::Result<()>
```

### `unregister_all`

```rust
pub async fn unregister_all() -> crate::Result<()>
```

### `is_registered`

```rust
pub async fn is_registered(shortcut: &str) -> crate::Result<bool>
```
