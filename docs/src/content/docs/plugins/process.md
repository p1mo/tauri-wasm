---
title: Process
description: "exit and relaunch quit the process. The end-to-end app does not call them."
sidebar:
  order: 19
---

`exit` and `relaunch` quit the process. The end-to-end app does not call them.

Import `tauri_wasm_rs::plugin::process`. Feature `process`. Linux, macOS, Windows, Android, iOS. End-to-end: not called.

```rust
// This ends the process.
tauri_wasm_rs::plugin::process::exit(0).await?;
```

## Commands

- `plugin:process|exit`
- `plugin:process|restart`

## Functions

### `exit`

```rust
pub async fn exit(code: i32) -> crate::Result<()>
```

### `relaunch`

```rust
pub async fn relaunch() -> crate::Result<()>
```
