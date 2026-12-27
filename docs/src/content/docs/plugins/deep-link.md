---
title: Deep link
description: "Also enables event. register and unregister are Linux and Windows. The other systems return unsupported. The end-to-end app calls get_current."
sidebar:
  order: 6
---

Also enables `event`. `register` and `unregister` are Linux and Windows. The other systems return unsupported. The end-to-end app calls `get_current`.

Import `tauri_wasm_rs::plugin::deep_link`. Feature `deep-link`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
let urls = tauri_wasm_rs::plugin::deep_link::get_current().await?;
```

## Commands

- `plugin:deep-link|get_current`
- `plugin:deep-link|register`
- `plugin:deep-link|unregister`
- `plugin:deep-link|is_registered`

## Functions

### `get_current`

```rust
pub async fn get_current() -> crate::Result<Option<Vec<String>>>
```

### `register`

```rust
pub async fn register(protocol: &str) -> crate::Result<()>
```

### `unregister`

```rust
pub async fn unregister(protocol: &str) -> crate::Result<()>
```

### `is_registered`

```rust
pub async fn is_registered(protocol: &str) -> crate::Result<bool>
```

### `on_open_url`

Run `handler` each time the OS opens this app with a URL while it is running.

```rust
pub async fn on_open_url<F>(handler: F) -> crate::Result<Unlisten> where F: FnMut(Event<Vec<String>>) + 'static,
```
