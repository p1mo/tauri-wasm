---
title: Clipboard
description: "Read and write the system clipboard."
sidebar:
  order: 5
---

Read and write the system clipboard.

Import `tauri_wasm_rs::plugin::clipboard_manager`. Feature `clipboard-manager`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::clipboard_manager;

clipboard_manager::write_text("tauri-wasm", None).await?;
let text = clipboard_manager::read_text().await?;
```

## Commands

- `plugin:clipboard-manager|write_text`
- `plugin:clipboard-manager|read_text`
- `plugin:clipboard-manager|write_image`
- `plugin:clipboard-manager|read_image`
- `plugin:clipboard-manager|write_html`
- `plugin:clipboard-manager|clear`
- `plugin:clipboard-manager|write_secret`

## Functions

### `write_text`

```rust
pub async fn write_text(text: &str, label: Option<&str>) -> crate::Result<()>
```

### `read_text`

```rust
pub async fn read_text() -> crate::Result<String>
```

### `write_image`

```rust
pub async fn write_image(rid: u32) -> crate::Result<()>
```

### `read_image`

```rust
pub async fn read_image() -> crate::Result<u32>
```

### `write_html`

```rust
pub async fn write_html(html: &str, alt_text: Option<&str>) -> crate::Result<()>
```

### `clear`

```rust
pub async fn clear() -> crate::Result<()>
```

### `write_secret`

```rust
pub async fn write_secret(text: &str) -> crate::Result<()>
```
