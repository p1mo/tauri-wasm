---
title: Mocks
description: "Replace invoke in unit tests. Do not call this from a real window. It is not the end-to-end app."
sidebar:
  order: 7
---

Replace `invoke` in unit tests. Do not call this from a real window. It is not the end-to-end app.

Import `tauri_wasm_rs::api::mocks`. Feature `mocks`. Tests only. Not a device.. End-to-end: not called.

```rust
use tauri_wasm_rs::api::mocks::{clear_mocks, mock_ipc, mock_windows};
use wasm_bindgen::JsValue;

mock_windows("main")?;
mock_ipc(|cmd, _args| {
    assert_eq!(cmd, "plugin:app|name");
    Ok(JsValue::from_str("Demo"))
})?;
clear_mocks()?;
```

## Functions

### `mock_ipc`

Replace `invoke` with `handler(cmd, args) -> JsValue`.

The handler runs on the JS thread. Return a plain value; it is wrapped in a resolved `Promise`.

```rust
pub fn mock_ipc<F>(handler: F) -> Result<(), Error> where F: FnMut(String, JsValue) -> Result<JsValue, JsValue> + 'static,
```

### `mock_windows`

Point `metadata.currentWindow.label` and `metadata.currentWebview` at `label`.

```rust
pub fn mock_windows(label: &str) -> Result<(), Error>
```

### `mock_convert_file_src`

Install a `convertFileSrc` that builds `protocol://localhost/<path>`.

```rust
pub fn mock_convert_file_src(protocol_scheme: &str) -> Result<(), Error>
```

### `clear_mocks`

Restore the internals object captured by the first [`mock_ipc`] call.

```rust
pub fn clear_mocks() -> Result<(), Error>
```
