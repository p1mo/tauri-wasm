---
title: Biometric
description: "Status and authentication. macOS, Android, and iOS. The end-to-end app only checks status."
sidebar:
  order: 3
---

Status and authentication. macOS, Android, and iOS. The end-to-end app only checks status.

Import `tauri_wasm_rs::plugin::biometric`. Feature `biometric`. macOS, Android, iOS. End-to-end: called, and a failure does not fail the run.

```rust
let status = tauri_wasm_rs::plugin::biometric::check_status().await?;
```

## Commands

- `plugin:biometric|status`
- `plugin:biometric|authenticate`
- `plugin:biometric|biometric_cipher`

## Functions

### `check_status`

```rust
pub async fn check_status() -> crate::Result<Value>
```

### `authenticate`

```rust
pub async fn authenticate(reason: &str, options: Option<&Value>) -> crate::Result<Value>
```

### `biometric_cipher`

```rust
pub async fn biometric_cipher(reason: &str, options: Option<&Value>) -> crate::Result<Value>
```
