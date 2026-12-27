---
title: IPC, channels, and resources
description: How a Rust call becomes a Tauri command, and how to get off the callback.
sidebar:
  order: 3
---

Tauri's webview runtime installs `globalThis.__TAURI_INTERNALS__` before your page runs. This crate uses four functions on that object:

| Internals | Used for |
| --- | --- |
| `invoke(cmd, args, options)` | Every command. `args` is JSON or a `Uint8Array`. |
| `transformCallback(fn, once)` | `Channel`, event handlers, plugin listeners. Returns a numeric id. |
| `unregisterCallback(id)` | Dropping a `Channel` or `Callback`. |
| `convertFileSrc(path, protocol)` | `convert_file_src`. Default protocol is `asset`. |
| `metadata.currentWindow.label` | `Window::get_current`. |

`is_tauri()` reads the `isTauri` global. If internals are missing, commands return `Error::NotTauri`.

## Commands

```text
plugin:<name>|<command>
```

Examples: `plugin:app|name`, `plugin:fs|read_text_file`, `plugin:event|listen`. Custom commands use the name you registered, with no `plugin:` prefix.

`invoke` deserializes the response with `serde_wasm_bindgen`. `invoke_void` ignores a null body. `invoke_raw` sends a byte body, which `fs` writes and `http` fetches use. Headers go through `InvokeOptions` and arrive on the Rust side as `Request::headers`.

## Channels

A `Channel<T>` serializes as the string `__CHANNEL__:<id>`. Tauri already understands that token, so plugin options that take a JavaScript callback take a `Channel` here instead.

Messages are delivered in order. An `{ "end": true, "index": n }` frame closes the channel. Dropping the channel unregisters the callback.

Plugin events use the same idea via `add_plugin_listener`, which calls `plugin:<name>|register_listener` and falls back to the pre-2.1 `registerListener` name.

## Resources

Images, files, stores, tray icons, menu items, and updater downloads are resource ids (`rid: u32`). `Resource::close` calls `plugin:resources|close`. Dropping a response body that is still open schedules a cancel so the host does not keep the body forever.

## Events

`plugin:event|listen` returns a numeric id. `Unlisten` calls `plugin:event|unlisten` on drop. `tauri://created` and `tauri://error` are local: creating a window emits them in-process and does not round-trip through IPC.

## Errors

| Variant | When |
| --- | --- |
| `Command` | The backend rejected the invoke, or a JS value could not be read. |
| `Serde` | Arguments or the response did not match the Rust type. |
| `NotTauri` | `__TAURI_INTERNALS__` is missing. |
