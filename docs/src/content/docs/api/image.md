---
title: Image
description: "RGBA images in the Tauri resource table."
sidebar:
  order: 5
---

RGBA images in the Tauri resource table.

Import `tauri_wasm_rs::api::image`. Feature `image`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::api::image::Image;

let image = Image::new(&[255, 0, 0, 255], 1, 1).await?;
let size = image.size().await?;
```

## Commands

- `plugin:image|new`
- `plugin:image|from_bytes`
- `plugin:image|from_path`
- `plugin:image|rgba`
- `plugin:image|size`

## Functions

### `Image::from_rid`

```rust
pub fn from_rid(rid: u32) -> Self
```

### `Image::rid`

```rust
pub fn rid(&self) -> u32
```

### `Image::new`

```rust
pub async fn new(rgba: &[u8], width: u32, height: u32) -> crate::Result<Self>
```

### `Image::from_bytes`

```rust
pub async fn from_bytes(bytes: &[u8]) -> crate::Result<Self>
```

### `Image::from_path`

```rust
pub async fn from_path(path: impl AsRef<str>) -> crate::Result<Self>
```

### `Image::rgba`

```rust
pub async fn rgba(&self) -> crate::Result<Vec<u8>>
```

### `Image::size`

```rust
pub async fn size(&self) -> crate::Result<ImageSize>
```

### `Image::close`

```rust
pub async fn close(self) -> crate::Result<()>
```

## Types

### `Image`

An icon or image living in the Rust process.

```rust
pub struct Image {
resource: Resource,
}
```

### `ImageSize`

```rust
pub struct ImageSize {
pub width: u32,
pub height: u32,
}
```
