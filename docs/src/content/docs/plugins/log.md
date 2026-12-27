---
title: Log
description: "Forwards a line to the log plugin. Also enables event."
sidebar:
  order: 13
---

Forwards a line to the log plugin. Also enables `event`.

Import `tauri_wasm_rs::plugin::log`. Feature `log`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::log::{self, LogLevel, LogOptions};

log::log(LogLevel::Info, "ready", &LogOptions::default()).await?;
```

## Commands

- `plugin:log|log`

## Functions

### `log`

```rust
pub async fn log(level: LogLevel, message: &str, options: &LogOptions) -> crate::Result<()>
```

### `error`

```rust
pub async fn error(message: &str, options: &LogOptions) -> crate::Result<()>
```

### `warn`

```rust
pub async fn warn(message: &str, options: &LogOptions) -> crate::Result<()>
```

### `info`

```rust
pub async fn info(message: &str, options: &LogOptions) -> crate::Result<()>
```

### `debug`

```rust
pub async fn debug(message: &str, options: &LogOptions) -> crate::Result<()>
```

### `trace`

```rust
pub async fn trace(message: &str, options: &LogOptions) -> crate::Result<()>
```

### `attach_logger`

Receives records the Rust side emits on `log://log`.

```rust
pub async fn attach_logger<F>(mut handler: F) -> crate::Result<Unlisten> where F: FnMut(LogRecord) + 'static,
```

## Types

### `LogLevel`

`#[repr(u16)]`

```rust
pub enum LogLevel {
Trace = 1,
Debug = 2,
Info = 3,
Warn = 4,
Error = 5,
}
```

### `LogOptions`

```rust
pub struct LogOptions {
pub file: Option<String>,
pub line: Option<u32>,
pub key_values: Option<BTreeMap<String, String>>,
}
```

### `LogRecord`

```rust
pub struct LogRecord {
pub level: u16,
pub message: String,
}
```
