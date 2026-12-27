---
title: Testing
description: A real Tauri app drives the crate. A fake bridge covers the contract.
sidebar:
  order: 4
---

## End to end

[`e2e/`](https://github.com/p1mo/tauri-wasm/tree/main/e2e) is a Tauri 2.13 app. Its window loads a wasm build of this crate. `withGlobalTauri` is off. The page calls app, window, webview, menu, path, fs, store, http, shell, sql, log, clipboard, notification, autostart, global shortcut, deep link, cli, window state, positioner, websocket, upload, stronghold, and geolocation. Mobile-only plugins (barcode, nfc) and anything that needs a device (biometric, haptics, tray, updater) are called too. A command error from the real runtime is recorded, not treated as a missing bridge.

Dialogs and `opener` are registered and not invoked. Those commands wait for a person.

```sh
sh scripts/e2e.sh
```

The app listens on `127.0.0.1:17321` for http, upload, websocket, and the updater probe. It exits 0 when the hard checks pass. [`.github/workflows/e2e.yml`](https://github.com/p1mo/tauri-wasm/blob/main/.github/workflows/e2e.yml) runs this on push to `main`, under Xvfb, same trigger as the docs site.

## Contract

You do not need a window to prove a call serializes. `mocks` replaces `invoke` with a Rust closure.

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

`src/e2e.rs` (feature `e2e`) calls every public function against that fake backend.

```sh
sh scripts/contract.sh
```
