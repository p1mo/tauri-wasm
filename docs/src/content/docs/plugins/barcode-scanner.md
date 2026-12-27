---
title: Barcode scanner
description: "Camera barcode scan. The plugin crate is #![cfg(mobile)], so a desktop app cannot register it. The end-to-end call is soft."
sidebar:
  order: 2
---

Camera barcode scan. The plugin crate is `#![cfg(mobile)]`, so a desktop app cannot register it. The end-to-end call is soft.

Import `tauri_wasm_rs::plugin::barcode_scanner`. Feature `barcode-scanner`. Android, iOS. End-to-end: called, and a failure does not fail the run.

```rust
let status = tauri_wasm_rs::plugin::barcode_scanner::check_permissions().await?;
```

## Commands

- `plugin:barcode-scanner|scan`
- `plugin:barcode-scanner|cancel`
- `plugin:barcode-scanner|open_app_settings`

## Functions

### `scan`

```rust
pub async fn scan(options: Option<&Value>) -> crate::Result<Value>
```

### `cancel`

```rust
pub async fn cancel() -> crate::Result<()>
```

### `check_permissions`

```rust
pub async fn check_permissions() -> crate::Result<Value>
```

### `request_permissions`

```rust
pub async fn request_permissions() -> crate::Result<Value>
```

### `open_app_settings`

```rust
pub async fn open_app_settings() -> crate::Result<()>
```
