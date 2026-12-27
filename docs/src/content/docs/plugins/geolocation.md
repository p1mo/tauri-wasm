---
title: Geolocation
description: "Permission and position. The end-to-end app checks permission and does not wait for a GPS fix."
sidebar:
  order: 9
---

Permission and position. The end-to-end app checks permission and does not wait for a GPS fix.

Import `tauri_wasm_rs::plugin::geolocation`. Feature `geolocation`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
let status = tauri_wasm_rs::plugin::geolocation::check_permissions().await?;
```

## Commands

- `plugin:geolocation|get_current_position`
- `plugin:geolocation|watch_position`
- `plugin:geolocation|clear_watch`
- `plugin:geolocation|request_permissions`

## Functions

### `Watcher::id`

```rust
pub fn id(&self) -> u32
```

### `Watcher::clear`

```rust
pub async fn clear(self) -> crate::Result<()>
```

### `get_current_position`

```rust
pub async fn get_current_position(options: Option<&PositionOptions>) -> crate::Result<Position>
```

### `watch_position`

`on_position` receives a fix. `on_error` receives the error string the plugin sends on the same channel.

```rust
pub async fn watch_position<F, E>( options: &PositionOptions, mut on_position: F, mut on_error: E, ) -> crate::Result<Watcher> where F: FnMut(Position) + 'static, E: FnMut(String) + 'static,
```

### `clear_watch`

```rust
pub async fn clear_watch(channel_id: u32) -> crate::Result<()>
```

### `check_permissions`

```rust
pub async fn check_permissions() -> crate::Result<PermissionStatus>
```

### `request_permissions`

```rust
pub async fn request_permissions(permissions: Option<&[&str]>) -> crate::Result<PermissionStatus>
```

## Types

### `PositionOptions`

```rust
pub struct PositionOptions {
pub enable_high_accuracy: bool,
pub timeout: u64,
pub maximum_age: u64,
}
```

### `Coordinates`

```rust
pub struct Coordinates {
pub latitude: f64,
pub longitude: f64,
pub accuracy: f64,
pub altitude_accuracy: Option<f64>,
pub altitude: Option<f64>,
pub speed: Option<f64>,
pub heading: Option<f64>,
}
```

### `Position`

```rust
pub struct Position {
pub timestamp: f64,
pub coords: Coordinates,
}
```

### `PermissionStatus`

```rust
pub struct PermissionStatus {
pub location: PermissionState,
pub coarse_location: PermissionState,
}
```

### `Watcher`

A position watch. Dropping it does not stop the native watcher; call [`Watcher::clear`].

```rust
pub struct Watcher {
id: u32,
_channel: Channel<serde_json::Value>,
}
```
