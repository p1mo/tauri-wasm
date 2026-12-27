<p align="center">
  <a href="https://github.com/p1mo/tauri-wasm">
    <img src=".github/banner.png" alt="tauri-wasm" width="100%">
  </a>
</p>

<p align="center">
  <b>The Tauri 2 API, in Rust, inside the webview.</b><br>
  No JavaScript. No <code>withGlobalTauri</code>. IPC goes through <code>__TAURI_INTERNALS__</code>.
</p>

<p align="center">
  <a href="https://p1mo.github.io/tauri-wasm/"><img src="https://img.shields.io/badge/Guide-Starlight-2E9A8F?style=for-the-badge&labelColor=1B2430&logo=astro&logoColor=white" alt="guide"></a>
  <a href="https://p1mo.github.io/tauri-wasm/rustdoc/tauri_wasm_rs/"><img src="https://img.shields.io/badge/Rustdoc-Pages-6C8CFF?style=for-the-badge&labelColor=1B2430&logo=githubpages&logoColor=white" alt="rustdoc"></a>
  <a href="https://docs.rs/tauri-wasm-rs"><img src="https://img.shields.io/badge/docs.rs-0.2-E05D26?style=for-the-badge&labelColor=1B2430&logo=rust&logoColor=white" alt="docs.rs"></a>
  <a href="https://crates.io/crates/tauri-wasm-rs"><img src="https://img.shields.io/badge/crates.io-v0.2.0-C45A28?style=for-the-badge&labelColor=1B2430&logo=rust&logoColor=white" alt="crates.io"></a>
  <a href="LICENSE_MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-3B6FE0?style=for-the-badge&labelColor=1B2430" alt="license"></a>
</p>

<p align="center"><img src="https://img.shields.io/badge/Tauri-2.13.1-FFC131?style=flat-square&labelColor=1B2430&logo=tauri&logoColor=white" alt="Tauri 2.13.1"> <img src="https://img.shields.io/badge/Rust-1.85-E05D26?style=flat-square&labelColor=1B2430&logo=rust&logoColor=white" alt="Rust 1.85"> <img src="https://img.shields.io/badge/WASM-pure%20Rust-654FF0?style=flat-square&labelColor=1B2430&logo=webassembly&logoColor=white" alt="pure Rust"> <img src="https://img.shields.io/badge/status-unofficial-8B9CB3?style=flat-square&labelColor=1B2430" alt="unofficial"></p>

## Install

No default features. Turn on what you call. `all` is the core API. `plugin-all` is every plugin.

```toml
[dependencies]
tauri-wasm-rs = { git = "https://github.com/p1mo/tauri-wasm", features = ["app", "window", "fs"] }
wasm-bindgen-futures = "0.4"
```

Published form, once 0.2 is on crates.io: `tauri-wasm-rs = { version = "0.2", features = ["app"] }`.

## Use

```rust
use tauri_wasm_rs::api::app::{get_name, get_version};
use tauri_wasm_rs::js::console;
use wasm_bindgen_futures::spawn_local;

fn main() {
    spawn_local(async move {
        let name = get_name().await.unwrap();
        let version = get_version().await.unwrap(); // semver::Version
        console::log(&format!("{name} {version}"));
    });
}
```

`listen` returns an `Unlisten` guard. Drop it to unsubscribe.

## 0.2

| 0.1 | 0.2 |
| --- | --- |
| `tauri_wasm` | `tauri_wasm_rs` |
| esbuild, guest JS, `.gitmodules` | direct IPC. Delete that tree. |
| `String` versions | `semver::Version` |
| `authenticator` | removed upstream |

Details, including what to delete: [Migrate](https://p1mo.github.io/tauri-wasm/migrate/).

## Tests

```sh
sh scripts/e2e.sh
```

That builds [e2e/](e2e) and opens it. The webview calls this crate through the real `__TAURI_INTERNALS__`, then the process exits 0 or 1. [`.github/workflows/e2e.yml`](.github/workflows/e2e.yml) runs it on push to `main`, same as docs. Dialogs and `opener` are registered and not clicked, because they would block a headless run.

`wasm-pack test --node --features e2e` is the fake-IPC contract check. It is not the end-to-end run.

## API

`device` is a 0.1 webview run. `full` means the guest API is covered.

| module | runs on | device | full |
| --- | --- | :---: | :---: |
| `app` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `core` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `dpi` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `event` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `image` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `menu` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `mocks` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `path` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `tray` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `webview` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `webview-window` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `window` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |

`console` is browser `console`, not Tauri. Always on. Desktop and mobile. Device yes. Full yes.

## Plugins

| module | runs on | device | full |
| --- | --- | :---: | :---: |
| `autostart` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `barcode-scanner` | <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `biometric` | <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `cli` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `clipboard-manager` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `deep-link` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `dialog` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `fs` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `geolocation` | <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `global-shortcut` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `haptics` | <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `http` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `log` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `nfc` | <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `notification` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `opener` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `os` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `positioner` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `process` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `shell` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `sql` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `store` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `stronghold` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `updater` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `upload` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `websocket` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> <img src="https://img.shields.io/badge/mobile-E36A2E?style=flat-square" alt="mobile"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |
| `window-state` | <img src="https://img.shields.io/badge/desktop-3B6FE0?style=flat-square" alt="desktop"> | <img src="https://img.shields.io/badge/no-5C6B7A?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-2EA44F?style=flat-square" alt="yes"> |

---

<p align="center">
  <a href="LICENSE_MIT">MIT</a> or <a href="LICENSE_APACHE-2.0">Apache-2.0</a>
</p>
