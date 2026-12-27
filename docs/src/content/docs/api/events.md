---
title: Events
description: Listen, emit, and stream Tauri events.
sidebar:
  order: 3
---

Feature: `event` (enables `futures`).

```rust
use tauri_wasm_rs::api::event::{self, EventTarget};

let unlisten = event::listen("demo://tick", |event: event::Event<String>| {
    let _payload = event.payload;
}).await?;

event::emit("demo://tick", &"now").await?;
event::emit_to(EventTarget::window("main"), "demo://tick", &"now").await?;

unlisten.unregister().await?;
```

`once` unregisters itself after the first payload. `listen_stream` returns a `futures::Stream` of `Event<T>`.

A string passed to `emit_to` is treated as `{ kind: "AnyLabel", label }`. `EventTarget` also has `Any`, `App`, `Window`, `Webview`, and `WebviewWindow`.

`TauriEvent` names the built-in events (`tauri://resize`, `tauri://move`, `tauri://close-requested`, drag-drop, theme, and the rest). Window helpers listen to those for you.

The listen id is a number. Dropping `Unlisten` sends `plugin:event|unlisten`.
