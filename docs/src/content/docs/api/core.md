---
title: Core
description: "Send any Tauri command. convert_file_src is what the end-to-end app checks."
sidebar:
  order: 2
---

Send any Tauri command. `convert_file_src` is what the end-to-end app checks.

Import `tauri_wasm_rs::api::core`. Feature `core`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::convert_file_src;

let url = convert_file_src("/tmp/notes.txt", None)?;
```

## Re-exports

- `crate::ipc::PermissionState`
- `crate::ipc::`

## Functions

### `invoke`

Send a command to the Tauri backend.

`args` is serialized as JSON. Pass [`Channel`] values directly; they become `__CHANNEL__:<id>` tokens. For a raw byte body, use [`invoke_raw`].

```rust
pub async fn invoke<R, A>(cmd: &str, args: &A) -> crate::Result<R> where R: DeserializeOwned, A: Serialize,
```

### `invoke_with`

[`invoke`] with extra IPC headers.

```rust
pub async fn invoke_with<R, A>(cmd: &str, args: &A, options: &InvokeOptions) -> crate::Result<R> where R: DeserializeOwned, A: Serialize,
```

### `invoke_void`

Invoke a command that returns no payload.

```rust
pub async fn invoke_void<A: Serialize>(cmd: &str, args: &A) -> crate::Result<()>
```

### `invoke_raw`

Send the whole request body as bytes (`application/octet-stream`).

```rust
pub async fn invoke_raw( cmd: &str, bytes: &[u8], options: Option<&InvokeOptions>, ) -> crate::Result<wasm_bindgen::JsValue>
```

### `transform_callback`

Register a JavaScript callback and return the id the backend can `eval`.

```rust
pub fn transform_callback<F>(handler: F, once: bool) -> crate::Result<crate::ipc::Callback> where F: FnMut(wasm_bindgen::JsValue) + 'static,
```
