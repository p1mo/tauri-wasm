---
title: What changed in 0.2
description: Breaking changes from the 0.1 JavaScript glue crate.
sidebar:
  order: 2
---

0.1 bundled esbuild output under `src/scripts` and called those modules from Rust. 0.2 deletes that pipeline. The same functions now call `__TAURI_INTERNALS__.invoke` directly, aimed at Tauri **2.13.1** and plugins-workspace branch `v2`.

## Delete from a 0.1 checkout

| Path | Why it is gone |
| --- | --- |
| `src/scripts/` | JavaScript glue |
| `build.js`, `build-tools.js`, `package.json` | esbuild |
| `makefile`, `.gitmodules` | submodule sync and `npm run build` |
| `tauri-v2/`, `tauri-plugins/` | submodules the build used to read |
| `src/plugin/authenticator.rs` | removed upstream |

Copy in `src/ipc.rs` and `src/types.rs`. They did not exist in 0.1. Overwrite `Cargo.toml`, `src/lib.rs`, and every file under `src/api` and `src/plugin`. The old `image`, `menu`, `tray`, `webview`, and `webview_window` files were empty stubs.

## Call-site changes

- Import `tauri_wasm_rs`, not `tauri_wasm`.
- `get_version` and `get_tauri_version` return `semver::Version`.
- `listen` returns an `Unlisten` guard. Drop it, or call `unregister`, to detach.
- `listen_stream` (feature `event`) is the `Stream` API.
- `BaseDirectory` discriminants match 2.13: `Audio = 1` through `Template = 23`. The 0.1 numbers were stale.
- Path helpers and `convert_file_src` return `String`.
- `withGlobalTauri` is not required. The old README said a future release would need it. This release calls the internals object instead, which Tauri injects without that flag.

## Features that are filled in

`menu`, `tray`, `webview`, `webview-window`, `image`, and the plugins that were stubs in 0.1 (`http`, `sql`, `store`, `shell`, `nfc`, and the rest of the catalog) now have real bindings. The **Tested** column in the README is still the 0.1 webview run. 0.2 is covered by the [IPC end-to-end suite](/testing/), not by a fresh device pass.
