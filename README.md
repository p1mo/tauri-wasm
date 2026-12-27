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

## Try it

[examples/sycamore](examples/sycamore) is a [Sycamore](https://github.com/sycamore-rs/sycamore) window. Each card calls one module through the real API and shows the devices that module runs on. **Run safe** skips dialog, opener, positioner, and process.

```sh
sh examples/sycamore/run.sh
```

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

## Devices

Each column is one device. Green is supported. Gray is not. The **e2e** column is the real Tauri app in [e2e/](e2e): green must pass, amber is called and a failure does not fail the run. Dialogs and opener are not clicked. `console` is the browser console, not Tauri. `mocks` is for tests. Haptics on desktop returns ok and does nothing. Barcode and NFC are not part of a desktop build. Biometric is macOS as well as phones. Deep-link `register` and `unregister` are Linux and Windows; the other devices still expose the API and return unsupported.

### API

| module | <img src="https://img.shields.io/badge/Linux-24292F?style=flat-square" alt="Linux"> | <img src="https://img.shields.io/badge/macOS-1C1C1E?style=flat-square" alt="macOS"> | <img src="https://img.shields.io/badge/Windows-0078D4?style=flat-square" alt="Windows"> | <img src="https://img.shields.io/badge/Android-1B5E20?style=flat-square" alt="Android"> | <img src="https://img.shields.io/badge/iOS-111111?style=flat-square" alt="iOS"> | &emsp; | <img src="https://img.shields.io/badge/e2e-1B2430?style=flat-square" alt="e2e"> |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `app` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `core` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `dpi` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> |
| `event` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `image` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `menu` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `mocks` | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> |
| `path` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `tray` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/soft-8A5A12?style=flat-square" alt="soft"> |
| `webview` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `webview-window` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> |
| `window` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `console` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> |

### Plugins

| module | <img src="https://img.shields.io/badge/Linux-24292F?style=flat-square" alt="Linux"> | <img src="https://img.shields.io/badge/macOS-1C1C1E?style=flat-square" alt="macOS"> | <img src="https://img.shields.io/badge/Windows-0078D4?style=flat-square" alt="Windows"> | <img src="https://img.shields.io/badge/Android-1B5E20?style=flat-square" alt="Android"> | <img src="https://img.shields.io/badge/iOS-111111?style=flat-square" alt="iOS"> | &emsp; | <img src="https://img.shields.io/badge/e2e-1B2430?style=flat-square" alt="e2e"> |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `autostart` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `barcode-scanner` | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/soft-8A5A12?style=flat-square" alt="soft"> |
| `biometric` | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/soft-8A5A12?style=flat-square" alt="soft"> |
| `cli` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `clipboard-manager` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `deep-link` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `dialog` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> |
| `fs` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `geolocation` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `global-shortcut` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `haptics` | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/soft-8A5A12?style=flat-square" alt="soft"> |
| `http` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `log` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `nfc` | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/soft-8A5A12?style=flat-square" alt="soft"> |
| `notification` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `opener` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> |
| `os` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `positioner` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `process` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> |
| `shell` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `sql` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `store` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `stronghold` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `updater` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/soft-8A5A12?style=flat-square" alt="soft"> |
| `upload` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `websocket` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |
| `window-state` | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | <img src="https://img.shields.io/badge/no-3A4450?style=flat-square" alt="no"> | &emsp; | <img src="https://img.shields.io/badge/yes-157347?style=flat-square" alt="yes"> |

---

<p align="center">
  <a href="LICENSE_MIT">MIT</a> or <a href="LICENSE_APACHE-2.0">Apache-2.0</a>
</p>
