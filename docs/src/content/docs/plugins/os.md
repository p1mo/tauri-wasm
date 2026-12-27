---
title: OS
description: "platform, arch, family, and eol are synchronous. hostname and the version fields are async."
sidebar:
  order: 17
---

`platform`, `arch`, `family`, and `eol` are synchronous. `hostname` and the version fields are async.

Import `tauri_wasm_rs::plugin::os`. Feature `os`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
let platform = tauri_wasm_rs::plugin::os::platform()?;
let host = tauri_wasm_rs::plugin::os::hostname().await?;
```

## Commands

- `plugin:os|locale`
- `plugin:os|hostname`

## Functions

### `eol`

```rust
pub fn eol() -> crate::Result<String>
```

### `platform`

```rust
pub fn platform() -> crate::Result<String>
```

### `version`

```rust
pub fn version() -> crate::Result<String>
```

### `family`

```rust
pub fn family() -> crate::Result<String>
```

### `os_type`

```rust
pub fn os_type() -> crate::Result<String>
```

### `arch`

```rust
pub fn arch() -> crate::Result<String>
```

### `exe_extension`

```rust
pub fn exe_extension() -> crate::Result<String>
```

### `locale`

```rust
pub async fn locale() -> crate::Result<Option<String>>
```

### `hostname`

```rust
pub async fn hostname() -> crate::Result<String>
```
