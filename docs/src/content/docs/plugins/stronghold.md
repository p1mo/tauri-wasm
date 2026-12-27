---
title: Stronghold
description: "An encrypted snapshot. The app supplies the password-to-key function when it registers the plugin."
sidebar:
  order: 23
---

An encrypted snapshot. The app supplies the password-to-key function when it registers the plugin.

Import `tauri_wasm_rs::plugin::stronghold`. Feature `stronghold`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::stronghold::Stronghold;

let hold = Stronghold::load("example.stronghold", "example-password").await?;
let client = hold.create_client("example").await?;
client.store().insert("k", b"v", None).await?;
let value = client.store().get("k").await?;
hold.save().await?;
```

## Commands

- `plugin:stronghold|initialize`
- `plugin:stronghold|destroy`
- `plugin:stronghold|load_client`
- `plugin:stronghold|create_client`
- `plugin:stronghold|save`
- `plugin:stronghold|get_store_record`
- `plugin:stronghold|save_store_record`
- `plugin:stronghold|remove_store_record`
- `plugin:stronghold|save_secret`
- `plugin:stronghold|remove_secret`
- `plugin:stronghold|execute_procedure`

## Functions

### `Location::generic`

```rust
pub fn generic(vault: impl Into<String>, record: impl Into<String>) -> Self
```

### `Location::counter`

```rust
pub fn counter(vault: impl Into<String>, counter: usize) -> Self
```

### `Stronghold::path`

```rust
pub fn path(&self) -> &str
```

### `Stronghold::load`

```rust
pub async fn load(path: &str, password: &str) -> crate::Result<Self>
```

### `Stronghold::unload`

```rust
pub async fn unload(&self) -> crate::Result<()>
```

### `Stronghold::load_client`

```rust
pub async fn load_client(&self, name: &str) -> crate::Result<Client>
```

### `Stronghold::create_client`

```rust
pub async fn create_client(&self, name: &str) -> crate::Result<Client>
```

### `Stronghold::save`

```rust
pub async fn save(&self) -> crate::Result<()>
```

### `Client::name`

```rust
pub fn name(&self) -> &str
```

### `Client::store`

```rust
pub fn store(&self) -> Store
```

### `Client::vault`

```rust
pub fn vault(&self, name: impl Into<String>) -> Vault
```

### `Store::get`

```rust
pub async fn get(&self, key: &str) -> crate::Result<Option<Vec<u8>>>
```

### `Store::insert`

```rust
pub async fn insert( &self, key: &str, value: &[u8], lifetime: Option<&Duration>, ) -> crate::Result<()>
```

### `Store::remove`

```rust
pub async fn remove(&self, key: &str) -> crate::Result<Option<Vec<u8>>>
```

### `Vault::insert`

```rust
pub async fn insert(&self, record_path: &str, secret: &[u8]) -> crate::Result<()>
```

### `Vault::remove`

```rust
pub async fn remove(&self, record_path: &str) -> crate::Result<()>
```

### `Vault::generate_slip10_seed`

```rust
pub async fn generate_slip10_seed( &self, output: &Location, size_bytes: Option<usize>, ) -> crate::Result<Vec<u8>>
```

### `Vault::derive_slip10`

```rust
pub async fn derive_slip10( &self, chain: &[u32], source: &str, source_location: &Location, output: &Location, ) -> crate::Result<Vec<u8>>
```

### `Vault::sign_ed25519`

```rust
pub async fn sign_ed25519(&self, private_key: &Location, msg: &str) -> crate::Result<Vec<u8>>
```

## Types

### `Duration`

```rust
pub struct Duration {
pub secs: u64,
pub nanos: u32,
}
```

### `Location`

```rust
pub enum Location {
Generic { vault: String, record: String },
Counter { vault: String, counter: usize },
}
```

### `Stronghold`

```rust
pub struct Stronghold {
path: String,
}
```

### `Client`

```rust
pub struct Client {
path: String,
name: String,
}
```

### `Store`

```rust
pub struct Store {
path: String,
client: String,
}
```

### `Vault`

```rust
pub struct Vault {
path: String,
client: String,
name: String,
}
```
