---
title: Upload
description: "Upload a file. Headers are a map. The method is POST, PUT, or PATCH."
sidebar:
  order: 25
---

Upload a file. Headers are a map. The method is `POST`, `PUT`, or `PATCH`.

Import `tauri_wasm_rs::plugin::upload`. Feature `upload`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::upload::{self, HttpMethod};

upload::upload("http://127.0.0.1:17321/upload", "/tmp/body.txt", &[], HttpMethod::Post, |_| {}).await?;
```

## Commands

- `plugin:upload|upload`
- `plugin:upload|download`

## Functions

### `upload`

```rust
pub async fn upload<F>( url: &str, file_path: &str, headers: &[(String, String)], method: HttpMethod, on_progress: F, ) -> crate::Result<String> where F: FnMut(Value) + 'static,
```

### `download`

```rust
pub async fn download<F>( url: &str, file_path: &str, headers: &[(String, String)], body: Option<&str>, on_progress: F, ) -> crate::Result<()> where F: FnMut(Value) + 'static,
```

## Types

### `HttpMethod`

```rust
pub enum HttpMethod {
Post,
Put,
Patch,
}
```
