---
title: Path
description: "App directories and path helpers. sep is synchronous."
sidebar:
  order: 8
---

App directories and path helpers. `sep` is synchronous.

Import `tauri_wasm_rs::api::path`. Feature `path`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::api::path;

let sep = path::sep()?;
let data = path::app_data_dir().await?;
```

## Commands

- `plugin:path|resolve_directory`
- `plugin:path|resolve_external_bin`
- `plugin:path|resolve`
- `plugin:path|normalize`
- `plugin:path|join`
- `plugin:path|dirname`
- `plugin:path|extname`
- `plugin:path|basename`
- `plugin:path|is_absolute`

## Re-exports

- `crate::BaseDirectory`

## Functions

### `app_config_dir`

```rust
pub async fn app_config_dir() -> crate::Result<String>
```

### `app_data_dir`

```rust
pub async fn app_data_dir() -> crate::Result<String>
```

### `app_local_data_dir`

```rust
pub async fn app_local_data_dir() -> crate::Result<String>
```

### `app_cache_dir`

```rust
pub async fn app_cache_dir() -> crate::Result<String>
```

### `app_log_dir`

```rust
pub async fn app_log_dir() -> crate::Result<String>
```

### `audio_dir`

```rust
pub async fn audio_dir() -> crate::Result<String>
```

### `cache_dir`

```rust
pub async fn cache_dir() -> crate::Result<String>
```

### `config_dir`

```rust
pub async fn config_dir() -> crate::Result<String>
```

### `data_dir`

```rust
pub async fn data_dir() -> crate::Result<String>
```

### `desktop_dir`

```rust
pub async fn desktop_dir() -> crate::Result<String>
```

### `document_dir`

```rust
pub async fn document_dir() -> crate::Result<String>
```

### `download_dir`

```rust
pub async fn download_dir() -> crate::Result<String>
```

### `executable_dir`

```rust
pub async fn executable_dir() -> crate::Result<String>
```

### `font_dir`

```rust
pub async fn font_dir() -> crate::Result<String>
```

### `home_dir`

```rust
pub async fn home_dir() -> crate::Result<String>
```

### `local_data_dir`

```rust
pub async fn local_data_dir() -> crate::Result<String>
```

### `picture_dir`

```rust
pub async fn picture_dir() -> crate::Result<String>
```

### `public_dir`

```rust
pub async fn public_dir() -> crate::Result<String>
```

### `resource_dir`

```rust
pub async fn resource_dir() -> crate::Result<String>
```

### `runtime_dir`

```rust
pub async fn runtime_dir() -> crate::Result<String>
```

### `template_dir`

```rust
pub async fn template_dir() -> crate::Result<String>
```

### `video_dir`

```rust
pub async fn video_dir() -> crate::Result<String>
```

### `temp_dir`

```rust
pub async fn temp_dir() -> crate::Result<String>
```

### `resolve_resource`

```rust
pub async fn resolve_resource(resource_path: impl AsRef<str>) -> crate::Result<String>
```

### `resolve_external_bin`

Added in Tauri 2.1. Resolves a sidecar name declared in `tauri.conf.json`.

```rust
pub async fn resolve_external_bin(name: impl AsRef<str>) -> crate::Result<String>
```

### `sep`

```rust
pub fn sep() -> crate::Result<String>
```

### `delimiter`

```rust
pub fn delimiter() -> crate::Result<String>
```

### `resolve_paths`

```rust
pub async fn resolve_paths<I, S>(paths: I) -> crate::Result<String> where I: IntoIterator<Item = S>, S: AsRef<str>,
```

### `normalize`

```rust
pub async fn normalize(path: impl AsRef<str>) -> crate::Result<String>
```

### `join`

```rust
pub async fn join<I, S>(paths: I) -> crate::Result<String> where I: IntoIterator<Item = S>, S: AsRef<str>,
```

### `dirname`

```rust
pub async fn dirname(path: impl AsRef<str>) -> crate::Result<String>
```

### `extname`

```rust
pub async fn extname(path: impl AsRef<str>) -> crate::Result<String>
```

### `basename`

```rust
pub async fn basename(path: impl AsRef<str>, ext: Option<&str>) -> crate::Result<String>
```

### `is_absolute`

```rust
pub async fn is_absolute(path: impl AsRef<str>) -> crate::Result<bool>
```

### `resolve`

Alias of [`resolve_paths`], matching the JavaScript `resolve` name.

```rust
pub async fn resolve<I, S>(paths: I) -> crate::Result<String> where I: IntoIterator<Item = S>, S: AsRef<str>,
```
