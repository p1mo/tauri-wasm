---
title: Opener
description: "Open a URL or path with the system handler. The end-to-end app does not call it, because it launches another program."
sidebar:
  order: 16
---

Open a URL or path with the system handler. The end-to-end app does not call it, because it launches another program.

Import `tauri_wasm_rs::plugin::opener`. Feature `opener`. Linux, macOS, Windows, Android, iOS. End-to-end: not called.

```rust
tauri_wasm_rs::plugin::opener::open_url("https://example.com", None).await?;
```

## Commands

- `plugin:opener|open_url`
- `plugin:opener|open_path`
- `plugin:opener|reveal_item_in_dir`

## Functions

### `open_url`

```rust
pub async fn open_url(url: &str, with: Option<&str>) -> crate::Result<()>
```

### `open_path`

```rust
pub async fn open_path(path: &str, with: Option<&str>) -> crate::Result<()>
```

### `reveal_item_in_dir`

```rust
pub async fn reveal_item_in_dir<S: AsRef<str>>(paths: &[S]) -> crate::Result<()>
```
