---
title: Store
description: "A JSON file store. Also enables event."
sidebar:
  order: 22
---

A JSON file store. Also enables `event`.

Import `tauri_wasm_rs::plugin::store`. Feature `store`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::store;

let stored = store::load("example.json", None).await?;
stored.set("token", &"stored").await?;
let value = stored.get::<String>("token").await?;
```

## Commands

- `plugin:store|load`
- `plugin:store|get_store`
- `plugin:store|set`
- `plugin:store|get`
- `plugin:store|has`
- `plugin:store|delete`
- `plugin:store|clear`
- `plugin:store|reset`
- `plugin:store|keys`
- `plugin:store|values`
- `plugin:store|entries`
- `plugin:store|length`
- `plugin:store|reload`
- `plugin:store|save`

## Functions

### `Store::rid`

```rust
pub fn rid(&self) -> u32
```

### `Store::load`

```rust
pub async fn load(path: &str, options: Option<&StoreOptions>) -> crate::Result<Self>
```

### `Store::get_store`

```rust
pub async fn get_store(path: &str) -> crate::Result<Option<Self>>
```

### `Store::set`

```rust
pub async fn set<T: Serialize>(&self, key: &str, value: &T) -> crate::Result<()>
```

### `Store::get`

```rust
pub async fn get<T: DeserializeOwned>(&self, key: &str) -> crate::Result<Option<T>>
```

### `Store::has`

```rust
pub async fn has(&self, key: &str) -> crate::Result<bool>
```

### `Store::delete`

```rust
pub async fn delete(&self, key: &str) -> crate::Result<bool>
```

### `Store::clear`

```rust
pub async fn clear(&self) -> crate::Result<()>
```

### `Store::reset`

```rust
pub async fn reset(&self) -> crate::Result<()>
```

### `Store::keys`

```rust
pub async fn keys(&self) -> crate::Result<Vec<String>>
```

### `Store::values`

```rust
pub async fn values<T: DeserializeOwned>(&self) -> crate::Result<Vec<T>>
```

### `Store::entries`

```rust
pub async fn entries<T: DeserializeOwned>(&self) -> crate::Result<Vec<(String, T)>>
```

### `Store::length`

```rust
pub async fn length(&self) -> crate::Result<usize>
```

### `Store::reload`

```rust
pub async fn reload(&self, options: Option<&ReloadOptions>) -> crate::Result<()>
```

### `Store::save`

```rust
pub async fn save(&self) -> crate::Result<()>
```

### `Store::close`

```rust
pub async fn close(self) -> crate::Result<()>
```

### `Store::on_change`

```rust
pub async fn on_change<T, F>(&self, mut handler: F) -> crate::Result<Unlisten> where T: DeserializeOwned + 'static, F: FnMut(String, Option<T>) + 'static,
```

### `load`

```rust
pub async fn load(path: &str, options: Option<&StoreOptions>) -> crate::Result<Store>
```

### `get_store`

```rust
pub async fn get_store(path: &str) -> crate::Result<Option<Store>>
```

## Types

### `StoreOptions`

```rust
pub struct StoreOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub defaults: Option<Value>,
#[serde(skip_serializing_if = "Option::is_none")]
pub auto_save: Option<Value>,
#[serde(skip_serializing_if = "Option::is_none")]
pub serialize_fn_name: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub deserialize_fn_name: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub create_new: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub override_defaults: Option<bool>,
}
```

### `ReloadOptions`

```rust
pub struct ReloadOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub ignore_defaults: Option<bool>,
}
```

### `Store`

```rust
pub struct Store {
resource: Resource,
}
```
