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

### 0.2

The esbuild step and `src/scripts` are gone. Bindings call Tauri IPC directly.

- Targeted at Tauri **2.13.1** and plugins-workspace branch `v2`.
- Import path is `tauri_wasm_rs`. The 0.1 examples used `tauri_wasm`.
- `get_version` and `get_tauri_version` return `semver::Version`, not `String`. Enable the `app` feature for those.
- `listen` returns an `Unlisten` guard. Drop it to unsubscribe. `listen_stream` (feature `event`) is the `Stream` API.
- `BaseDirectory` discriminants match Tauri 2.13 (`Audio = 1` … `Template = 23`). The 0.1 numbers were stale.
- Path helpers and `convert_file_src` return `String`.
- `authenticator` was removed upstream and is not in this crate.
- `js::console` binds the browser `console` object. It is not Tauri glue, and it is always available (no feature flag).

---

<div align="center">
    <a href="https://docs.rs/tauri-wasm-rs">
        <img src="https://img.shields.io/badge/docs-0.2-6DA4AA">
    </a>
    <a href="https://p1mo.github.io/tauri-wasm/tauri_wasm">
        <img src="https://img.shields.io/badge/docs-github%20pages-6DA4AA">
    </a>
    <a href="/LICENSE_MIT"><img src="https://img.shields.io/badge/license-MIT-0084ff"></a>
    <a href="/LICENSE_APACHE-2.0"><img src="https://img.shields.io/badge/license-APACHE--2.0-0084ff"></a>
    <a href="https://crates.io/crates/tauri-wasm-rs"><img src="https://img.shields.io/crates/v/tauri-wasm-rs?style=flat-square"></a>
</div>

<div align="center">
    <img src="https://img.shields.io/badge/API_Version-2.13.1-FE7A36">
    <img src="https://img.shields.io/badge/tauri--wasm--rs-unofficial-FE7A36">
    <a href="https://github.com/JonasKruckenberg/tauri-sys"><img src="https://img.shields.io/badge/tauri__sys-tauri_v1-65B741"></a>
</div>

### Cargo.toml

There are no default features. `all` turns on the core API. `plugin-all` turns on every plugin — don't, unless you really registered all of them in the Tauri app. `deep-link`, `log`, and `store` also enable `event`.

```toml
[dependencies]
tauri-wasm-rs = { git = "https://github.com/p1mo/tauri-wasm", features = [
    "app",
    "window",
    "fs",
] }
wasm-bindgen-futures = "0.4"
```

Everything:

```toml
tauri-wasm-rs = { git = "https://github.com/p1mo/tauri-wasm", features = [
    "all",        # core API. prefer the modules you actually call
    "plugin-all", # every plugin. large. enable plugins one by one
] }
```

Once `0.2` is on crates.io, `tauri-wasm-rs = { version = "0.2", features = ["app"] }` is enough.

### Usage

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

`mocks::mock_ipc` replaces `__TAURI_INTERNALS__.invoke` so wasm tests can run outside a Tauri webview.

Channels serialize as the `__CHANNEL__:<id>` token Tauri already understands. Dropping `Unlisten`, `Channel`, or a response body unregisters the callback or closes the resource.

---

## Features

**Done** means the 0.2 binding is in the crate (the old empty stubs are filled in). **Full** means it covers the matching guest API. **Tested** is unchanged from 0.1: a real webview run, not just `cargo check`. The 0.2 IPC path has not been re-run on device, so do not treat a green **Tested** badge as a 0.2 sign-off.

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

### `console` example

```rust
use tauri_wasm_rs::js::console;

fn main() {
    console::log("Something to log.");
}
```

---

## Tauri v1

The v1 bindings live in [tauri-sys](https://github.com/JonasKruckenberg/tauri-sys). This crate is v2 only.

## License

MIT OR Apache-2.0
