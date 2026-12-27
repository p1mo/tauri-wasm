---
title: Console
description: "The webview console object. This is not a Tauri command and it does not need a feature flag."
sidebar:
  order: 13
---

The webview `console` object. This is not a Tauri command and it does not need a feature flag.

Import `tauri_wasm_rs::js::console`. Feature `always on`. Linux, macOS, Windows, Android, iOS. End-to-end: not called.

```rust
use tauri_wasm_rs::js::console;

console::info("hello from Rust");
```

## Functions

### `clear`

```rust
pub fn clear();
```

### `debug`

```rust
pub fn debug(message: &str);
```

### `error`

```rust
pub fn error(message: &str);
```

### `info`

```rust
pub fn info(message: &str);
```

### `log`

```rust
pub fn log(message: &str);
```

### `warn`

```rust
pub fn warn(message: &str);
```
