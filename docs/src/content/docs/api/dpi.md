---
title: DPI
description: "Logical and physical sizes and positions. Serialization matches tauri::Size and tauri::Position. No IPC."
sidebar:
  order: 3
---

Logical and physical sizes and positions. Serialization matches `tauri::Size` and `tauri::Position`. No IPC.

Import `tauri_wasm_rs::api::dpi`. Feature `dpi`. Linux, macOS, Windows. End-to-end: not called.

```rust
use tauri_wasm_rs::api::dpi::LogicalSize;

let px = LogicalSize::new(800.0, 600.0).to_physical(2.0).round();
```

## Functions

### `LogicalSize::new`

```rust
pub fn new(width: f64, height: f64) -> Self
```

### `LogicalSize::to_physical`

```rust
pub fn to_physical(self, scale_factor: f64) -> PhysicalSize
```

### `PhysicalSize::new`

```rust
pub fn new(width: f64, height: f64) -> Self
```

### `PhysicalSize::to_logical`

```rust
pub fn to_logical(self, scale_factor: f64) -> LogicalSize
```

### `PhysicalSize::round`

Round to whole pixels, halves away from zero, matching Tauri 2.13.

```rust
pub fn round(self) -> Self
```

### `LogicalPosition::new`

```rust
pub fn new(x: f64, y: f64) -> Self
```

### `LogicalPosition::to_physical`

```rust
pub fn to_physical(self, scale_factor: f64) -> PhysicalPosition
```

### `LogicalPosition::round`

```rust
pub fn round(self) -> Self
```

### `PhysicalPosition::new`

```rust
pub fn new(x: f64, y: f64) -> Self
```

### `PhysicalPosition::to_logical`

```rust
pub fn to_logical(self, scale_factor: f64) -> LogicalPosition
```

### `PhysicalPosition::round`

```rust
pub fn round(self) -> Self
```

### `Size::to_logical`

```rust
pub fn to_logical(self, scale_factor: f64) -> LogicalSize
```

### `Size::to_physical`

```rust
pub fn to_physical(self, scale_factor: f64) -> PhysicalSize
```

## Types

### `LogicalSize`

A size in logical pixels.

```rust
pub struct LogicalSize {
pub width: f64,
pub height: f64,
}
```

### `PhysicalSize`

A size in physical pixels.

```rust
pub struct PhysicalSize {
pub width: f64,
pub height: f64,
}
```

### `LogicalPosition`

A position in logical pixels.

```rust
pub struct LogicalPosition {
pub x: f64,
pub y: f64,
}
```

### `PhysicalPosition`

A position in physical pixels.

```rust
pub struct PhysicalPosition {
pub x: f64,
pub y: f64,
}
```

### `Size`

A size that serializes as a `tauri::Size`.

```rust
pub enum Size {
Logical { width: f64, height: f64 },
Physical { width: f64, height: f64 },
}
```

### `Position`

A position that serializes as a `tauri::Position`.

```rust
pub enum Position {
Logical { x: f64, y: f64 },
Physical { x: f64, y: f64 },
}
```

### `Pixel`

One logical or physical pixel length, used by size constraints.

```rust
pub enum Pixel {
Logical(f64),
Physical(f64),
}
```
