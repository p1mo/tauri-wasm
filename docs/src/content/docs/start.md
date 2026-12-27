---
title: Install
description: Add tauri-wasm-rs to a wasm frontend and call the first command.
sidebar:
  order: 1
---

The package name is `tauri-wasm-rs`. The Rust import path is `tauri_wasm_rs`. There are no default features.

```toml
[dependencies]
tauri-wasm-rs = { git = "https://github.com/p1mo/tauri-wasm", features = ["app", "window"] }
wasm-bindgen-futures = "0.4"
```

After 0.2 is on crates.io:

```toml
tauri-wasm-rs = { version = "0.2", features = ["app", "window"] }
```

`all` turns on the core API. `plugin-all` turns on every plugin. Prefer the modules you actually registered in the Tauri app. `deep-link`, `log`, and `store` also enable `event`.

## First call

The page must be the webview Tauri created. `__TAURI_INTERNALS__` is injected for you. Do not set `app.withGlobalTauri`.

```rust
use tauri_wasm_rs::api::app::{get_name, get_version};
use tauri_wasm_rs::js::console;
use wasm_bindgen_futures::spawn_local;

fn start() {
    spawn_local(async move {
        let name = get_name().await.unwrap();
        let version = get_version().await.unwrap();
        console::log(&format!("{name} {version}"));
    });
}
```

`get_version` returns `semver::Version` and needs the `app` feature, which pulls in `semver`.

`js::console` binds the browser `console` object. It is always available and is not a Tauri command.

## Custom commands

Enable `core` and call whatever you registered with `#[tauri::command]`:

```rust
use serde::Deserialize;
use tauri_wasm_rs::api::core::invoke;

#[derive(Deserialize)]
struct Greet { message: String }

let greet: Greet = invoke("greet", &serde_json::json!({ "name": "Ada" })).await?;
```

Arguments are serialized as camelCase JSON, matching the official JavaScript guest API.

## What the host app still has to do

This crate does not configure capabilities, permissions, or plugin registration. If `fs` is not in the Tauri app, `plugin:fs|*` commands fail at runtime even though the Rust call type-checks. `is_tauri()` is the check for "am I inside a webview at all".
