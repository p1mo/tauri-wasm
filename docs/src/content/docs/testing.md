---
title: Testing
description: Fake the Tauri bridge in wasm tests, and run the full IPC suite in CI.
sidebar:
  order: 4
---

You do not need a Tauri window to prove a call serializes and parses. `mocks` (part of `all`) replaces `invoke` with a Rust closure.

```rust
use tauri_wasm_rs::api::mocks::{clear_mocks, mock_ipc, mock_windows};
use wasm_bindgen::JsValue;

mock_windows("main").unwrap();
mock_ipc(|cmd, _args| {
    assert_eq!(cmd, "plugin:app|name");
    Ok(JsValue::from_str("Demo"))
})
.unwrap();

let name = tauri_wasm_rs::api::app::get_name().await.unwrap();
assert_eq!(name, "Demo");
clear_mocks().unwrap();
```

`mock_convert_file_src("asset")` installs a `convertFileSrc` that returns `asset://asset.localhost/<encoded>`.

The closure must return a plain value. The mock wraps it in a resolved `Promise`, which is what `invoke` awaits. Return the JSON shape the real command returns, not a `Result` string.

## The end-to-end suite

`src/e2e.rs` turns on with the `e2e` feature (`all` plus `plugin-all`). One wasm test calls the public functions in every module: app, window, webview, menu, tray, and each plugin. The fake backend records the command name and returns a 2.13-shaped payload. A missing command or a parse failure fails the test.

From a checkout:

```sh
cargo test --all-features
cargo check --all-features --target wasm32-unknown-unknown
wasm-pack test --node --features e2e
```

`scripts/e2e.sh` runs those three. GitHub Actions workflow [`.github/workflows/e2e.yml`](https://github.com/p1mo/tauri-wasm/blob/main/.github/workflows/e2e.yml) runs the host tests and the wasm suite on every push and pull request.

This is an IPC contract test. It does not open a window, touch the disk, or talk to a device. NFC, biometric, and the barcode scanner still need a real handset before you ship them. The suite's job is to catch a renamed command, a camelCase mismatch, or a response struct that no longer deserializes.
