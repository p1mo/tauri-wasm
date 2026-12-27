---
title: Events
description: "listen returns an Unlisten guard. Drop it to unsubscribe."
sidebar:
  order: 4
---

`listen` returns an `Unlisten` guard. Drop it to unsubscribe.

Import `tauri_wasm_rs::api::event`. Feature `event`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::api::event::{self, Event};

let unlisten = event::listen("tick", |event: Event<String>| {
    let _ = event.payload;
}).await?;
event::emit("tick", &"now").await?;
drop(unlisten);
```

## Commands

- `plugin:event|unlisten`
- `plugin:event|listen`
- `plugin:event|emit`
- `plugin:event|emit_to`

## Functions

### `TauriEvent::as_str`

```rust
pub fn as_str(self) -> &'static str
```

### `EventTarget::any_label`

```rust
pub fn any_label(label: impl Into<String>) -> Self
```

### `EventTarget::window`

```rust
pub fn window(label: impl Into<String>) -> Self
```

### `EventTarget::webview`

```rust
pub fn webview(label: impl Into<String>) -> Self
```

### `Unlisten::unregister`

```rust
pub async fn unregister(mut self) -> crate::Result<()>
```

### `listen`

Listen until [`Unlisten`] is dropped or [`Unlisten::unregister`] is called.

```rust
pub async fn listen<T, F>(event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten> where T: DeserializeOwned + 'static, F: FnMut(Event<T>) + 'static,
```

### `listen_with`

```rust
pub async fn listen_with<T, F>( event: impl AsRef<str>, mut handler: F, options: EventOptions, ) -> crate::Result<Unlisten> where T: DeserializeOwned + 'static, F: FnMut(Event<T>) + 'static,
```

### `once`

Listen for a single event.

```rust
pub async fn once<T, F>(event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten> where T: DeserializeOwned + 'static, F: FnMut(Event<T>) + 'static,
```

### `once_with`

```rust
pub async fn once_with<T, F>( event: impl AsRef<str>, mut handler: F, options: EventOptions, ) -> crate::Result<Unlisten> where T: DeserializeOwned + 'static, F: FnMut(Event<T>) + 'static,
```

### `emit`

Emit an event to every target.

```rust
pub async fn emit<T: Serialize>(event: impl AsRef<str>, payload: &T) -> crate::Result<()>
```

### `emit_to`

Emit an event to one target. A string target means `{ kind: "AnyLabel", label }`.

```rust
pub async fn emit_to<T: Serialize>( target: impl Into<EmitTarget>, event: impl AsRef<str>, payload: &T, ) -> crate::Result<()>
```

### `listen_stream`

Listen and expose the events as a [`Stream`]. The listener is removed when the stream is dropped.

```rust
pub async fn listen_stream<T>(event: impl AsRef<str>) -> crate::Result<impl Stream<Item = Event<T>>> where T: DeserializeOwned + 'static,
```

## Types

### `TauriEvent`

Built-in event names emitted by Tauri.

```rust
pub enum TauriEvent {
WindowResized,
WindowMoved,
WindowCloseRequested,
WindowDestroyed,
WindowFocus,
WindowBlur,
WindowScaleFactorChanged,
WindowThemeChanged,
WindowCreated,
WebviewCreated,
DragEnter,
DragOver,
DragDrop,
DragLeave,
}
```

### `EventTarget`

Where an event is delivered.

```rust
pub enum EventTarget {
Any,
AnyLabel { label: String },
App,
Window { label: String },
Webview { label: String },
WebviewWindow { label: String },
}
```

### `Event`

An event delivered to a listener.

```rust
pub struct Event<T> {
pub event: String,
pub id: i64,
pub payload: T,
}
```

### `EventOptions`

```rust
pub struct EventOptions {
pub target: EventTarget,
}
```

### `Unlisten`

Stops a listener when unregistered or dropped.

```rust
pub struct Unlisten {
kind: UnlistenKind,
}
```

### `EmitTarget`

```rust
pub struct EmitTarget(EventTarget);
```
