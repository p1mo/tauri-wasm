<a href="https://github.com/p1mo/tauri-wasm"><img src=".github/banner.png" alt="tauri-wasm banner" /></a>

<h3 align="center">
    Pure Rust bindings for the
    <a href="https://v2.tauri.app/reference/javascript/api/">Tauri v2</a>
    API and plugins
</h3>

<p align="center">
    Commands go through <code>globalThis.__TAURI_INTERNALS__</code>, which the Tauri runtime injects into every webview.
    This crate ships no JavaScript or TypeScript, and it does <strong>not</strong> need <code>app.withGlobalTauri</code>.
</p>

---

<div align="center">
    <a href="https://p1mo.github.io/tauri-wasm/">
        <img src="https://img.shields.io/badge/guide-github%20pages-6DA4AA" alt="guide">
    </a>
    <a href="https://p1mo.github.io/tauri-wasm/rustdoc/tauri_wasm_rs/">
        <img src="https://img.shields.io/badge/rustdoc-github%20pages-6DA4AA" alt="rustdoc">
    </a>
    <a href="https://docs.rs/tauri-wasm-rs">
        <img src="https://img.shields.io/badge/docs.rs-0.2-6DA4AA" alt="docs.rs">
    </a>
    <a href="LICENSE_MIT"><img src="https://img.shields.io/badge/license-MIT-0084ff" alt="MIT"></a>
    <a href="LICENSE_APACHE-2.0"><img src="https://img.shields.io/badge/license-APACHE--2.0-0084ff" alt="Apache-2.0"></a>
    <a href="https://crates.io/crates/tauri-wasm-rs"><img src="https://img.shields.io/crates/v/tauri-wasm-rs?style=flat-square" alt="crates.io"></a>
</div>

<div align="center">
    <img src="https://img.shields.io/badge/API_Version-2.13.1-FE7A36" alt="Tauri 2.13.1">
    <img src="https://img.shields.io/badge/rust--version-1.85-FE7A36" alt="Rust 1.85">
    <img src="https://img.shields.io/badge/tauri--wasm--rs-unofficial-FE7A36" alt="unofficial">
</div>

The crates.io name is `tauri-wasm-rs`. The import path is `tauri_wasm_rs`. Rust **1.85**, edition 2024. Unofficial: this is not a Tauri project.

## Install

There are no default features. Enable the modules you call. `all` is the core API. `plugin-all` is every plugin — skip it unless the Tauri app registered all of them. `deep-link`, `log`, and `store` also enable `event`.

A plugin feature only reaches a plugin the **Rust** side registered. `fs` here does nothing if `tauri-plugin-fs` is not in the app.

```toml
[dependencies]
tauri-wasm-rs = { git = "https://github.com/p1mo/tauri-wasm", features = [
    "app",
    "window",
    "fs",
] }
wasm-bindgen-futures = "0.4"
```

Everything, if you really mean everything:

```toml
tauri-wasm-rs = { git = "https://github.com/p1mo/tauri-wasm", features = [
    "all",        # core API. prefer the modules you actually call
    "plugin-all", # every plugin. large
] }
```

Once `0.2` is on crates.io: `tauri-wasm-rs = { version = "0.2", features = ["app"] }`.

## Usage

```rust
use tauri_wasm_rs::api::app::{get_name, get_version};
use tauri_wasm_rs::js::console;
use wasm_bindgen_futures::spawn_local;

fn main() {
    spawn_local(async move {
        let name = get_name().await.unwrap();
        let version = get_version().await.unwrap();
        console::log(&format!("name: {name}, version: {version}"));
    });
}
```

`get_version` and `get_tauri_version` return `semver::Version`, not `String`. Both need the `app` feature.

`listen` returns an `Unlisten` guard. Drop it to unsubscribe. `listen_stream` (feature `event`) is the `Stream` API. Channels serialize as the `__CHANNEL__:<id>` token Tauri already understands. Dropping `Unlisten`, `Channel`, or a response body unregisters the callback or closes the resource.

`js::console` binds the browser `console` object. It is not Tauri glue, and it is always available.

```rust
use tauri_wasm_rs::js::console;

fn main() {
    console::log("Something to log.");
}
```

## Docs

The handbook is a [Starlight site](https://p1mo.github.io/tauri-wasm/). [Rustdoc](https://p1mo.github.io/tauri-wasm/rustdoc/tauri_wasm_rs/) is published beside it (the 0.1 URL `/tauri_wasm` was the old crate name). The same rustdoc is what [docs.rs](https://docs.rs/tauri-wasm-rs) will serve after publish. [`.github/workflows/docs.yml`](.github/workflows/docs.yml) builds both on `main`.

| | |
| --- | --- |
| [Start](https://p1mo.github.io/tauri-wasm/start/) | add the crate to a Tauri webview |
| [Migrate](https://p1mo.github.io/tauri-wasm/migrate/) | 0.1 to 0.2 |
| [IPC](https://p1mo.github.io/tauri-wasm/ipc/) | invoke, channels, resources |
| [Testing](https://p1mo.github.io/tauri-wasm/testing/) | `mock_ipc` and the e2e suite |
| [API](https://p1mo.github.io/tauri-wasm/api/app/) | app, window, events, path, menu |
| [Plugins](https://p1mo.github.io/tauri-wasm/plugins/) | fs, http, dialog, and the rest |

```sh
cd docs && npm ci && npm run dev
```

## 0.2

Targeted at Tauri **2.13.1** and plugins-workspace branch `v2`. The esbuild step and `src/scripts` are gone. Bindings call Tauri IPC directly.

- Import path is `tauri_wasm_rs`. The 0.1 examples used `tauri_wasm`.
- `BaseDirectory` discriminants match Tauri 2.13 (`Audio = 1` … `Template = 23`). The 0.1 numbers were stale.
- Path helpers and `convert_file_src` return `String`.
- `authenticator` was removed upstream and is not in this crate.

### Replacing a 0.1 tree

Delete the JavaScript build. Nothing in 0.2 reads it.

- `package.json`, `package-lock.json`, `build.js`, and the makefile npm step
- `src/scripts/`, guest-js, and any `*.js` / `*.ts` / `*.mjs` bindings
- `.gitmodules` and the submodule checkouts
- committed `dist/` or `pkg/` glue

Keep `src/` only if you are merging by hand. The 0.2 modules replace the 0.1 stubs.

## Tests

The **Tested** column in the table is a 0.1 webview run. A green badge is not a 0.2 device sign-off. What 0.2 does have is an IPC contract suite: every API module and every plugin is called through a fake `__TAURI_INTERNALS__`, and the suite checks the command name, the serde shape, and the value the binding returns. That is `src/e2e.rs`. It does not open a window.

| Command | What it checks |
| --- | --- |
| `cargo test --all-features` | host tests |
| `cargo check --all-features --target wasm32-unknown-unknown` | the crate typechecks for wasm |
| `wasm-pack test --node --features e2e` | the IPC contract suite |

[`scripts/e2e.sh`](scripts/e2e.sh) runs all three. [`.github/workflows/e2e.yml`](.github/workflows/e2e.yml) runs them on push and pull request.

`mocks::mock_ipc` (feature `mocks`) is the same hook if you want your own handler. It replaces `__TAURI_INTERNALS__.invoke` so wasm tests can run outside a Tauri webview.

```rust
use tauri_wasm_rs::api::mocks::mock_ipc;
```

## Features

**Done** means the 0.2 binding is in the crate. The old empty stubs are filled in. **Full** means it covers the matching guest API. **Tested** means someone ran it in a real webview on 0.1.

<table>
    <thead>
        <tr>
            <th>Done</th>
            <th>Feature</th>
            <th>Type</th>
            <th>Platform</th>
            <th>Tested</th>
            <th>Full</th>
        </tr>
    </thead>
    <tbody>
        <tr>
            <td align="center">[x]</td>
            <td><code>app</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>core</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>dpi</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>event</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>image</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>menu</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>mocks</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>path</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>tray</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>webview-window</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>webview</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>window</code></td>
            <td align="center"><code>api</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr><td colspan="6">&nbsp;</td></tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>autostart</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>barcode-scanner</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>biometric</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>cli</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>clipboard-manager</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>deep-link</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>dialog</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>fs</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>geolocation</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>global-shortcut</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>haptics</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>http</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>log</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>nfc</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>notification</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>opener</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>os</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>positioner</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>process</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>shell</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>sql</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>store</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>stronghold</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>updater</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>upload</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>websocket</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>window-state</code></td>
            <td align="center"><code>plugin</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/NO-526D82"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
        <tr><td colspan="6">&nbsp;</td></tr>
        <tr>
            <td align="center">[x]</td>
            <td><code>console</code></td>
            <td align="center"><code>js</code></td>
            <td align="center">
                <img src="https://img.shields.io/badge/Desktop-3652AD">
                &nbsp;
                <img src="https://img.shields.io/badge/Mobile-FE7A36">
            </td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
            <td align="center"><img src="https://img.shields.io/badge/YES-24C620"></td>
        </tr>
    </tbody>
</table>

`authenticator` is not listed. It was removed from plugins-workspace and from this crate.

## Tauri v1

The v1 bindings live in [tauri-sys](https://github.com/JonasKruckenberg/tauri-sys). This crate is v2 only.

## License

MIT OR Apache-2.0
