---
title: Updater
description: "Check, download, and install. http:// endpoints need dangerousInsecureTransportProtocol. The end-to-end check is soft because the fixture is not a..."
sidebar:
  order: 24
---

Check, download, and install. `http://` endpoints need `dangerousInsecureTransportProtocol`. The end-to-end check is soft because the fixture is not a signed release.

Import `tauri_wasm_rs::plugin::updater`. Feature `updater`. Linux, macOS, Windows. End-to-end: called, and a failure does not fail the run.

```rust
match tauri_wasm_rs::plugin::updater::check(None).await? {
    Some(update) => println!("{}", update.version),
    None => {}
}
```

## Commands

- `plugin:updater|download`
- `plugin:updater|install`
- `plugin:updater|download_and_install`
- `plugin:updater|check`

## Functions

### `Update::rid`

```rust
pub fn rid(&self) -> u32
```

### `Update::download`

```rust
pub async fn download<F>( &mut self, options: Option<&DownloadOptions>, on_event: F, ) -> crate::Result<()> where F: FnMut(Value) + 'static,
```

### `Update::install`

```rust
pub async fn install(&mut self, options: Option<&InstallOptions>) -> crate::Result<()>
```

### `Update::download_and_install`

```rust
pub async fn download_and_install<F>( &self, download: Option<&DownloadOptions>, install: Option<&InstallOptions>, on_event: F, ) -> crate::Result<()> where F: FnMut(Value) + 'static,
```

### `Update::close`

```rust
pub async fn close(self) -> crate::Result<()>
```

### `check`

```rust
pub async fn check(options: Option<&CheckOptions>) -> crate::Result<Option<Update>>
```

## Types

### `CheckOptions`

```rust
pub struct CheckOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub headers: Option<Vec<(String, String)>>,
#[serde(skip_serializing_if = "Option::is_none")]
pub timeout: Option<u64>,
#[serde(skip_serializing_if = "Option::is_none")]
pub proxy: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub no_proxy: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub target: Option<String>,
}
```

### `DownloadOptions`

```rust
pub struct DownloadOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub headers: Option<Vec<(String, String)>>,
#[serde(skip_serializing_if = "Option::is_none")]
pub timeout: Option<u64>,
}
```

### `InstallOptions`

```rust
pub struct InstallOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub restart_after_install: Option<bool>,
}
```

### `Update`

```rust
pub struct Update {
resource: Resource,
pub current_version: String,
pub version: String,
pub date: Option<String>,
pub body: Option<String>,
pub raw_json: Value,
downloaded: Option<Resource>,
}
```
