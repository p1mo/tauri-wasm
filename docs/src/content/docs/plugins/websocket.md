---
title: WebSocket
description: "A WebSocket owned by the Rust plugin."
sidebar:
  order: 26
---

A WebSocket owned by the Rust plugin.

Import `tauri_wasm_rs::plugin::websocket`. Feature `websocket`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::websocket::{self, ConnectionConfig};

let socket = websocket::WebSocket::connect("ws://127.0.0.1:17321/ws", None::<&ConnectionConfig>, |_| {}).await?;
```

## Commands

- `plugin:websocket|connect`
- `plugin:websocket|send`

## Functions

### `MessageLimit::none`

```rust
pub fn none() -> Self
```

### `Message::text`

```rust
pub fn text(data: impl Into<String>) -> Self
```

### `Message::binary`

```rust
pub fn binary(data: impl Into<Vec<u8>>) -> Self
```

### `WebSocket::id`

```rust
pub fn id(&self) -> u32
```

### `WebSocket::connect`

```rust
pub async fn connect<F>( url: &str, config: Option<&ConnectionConfig>, on_message: F, ) -> crate::Result<Self> where F: FnMut(Message) + 'static,
```

### `WebSocket::send`

```rust
pub async fn send(&self, message: &Message) -> crate::Result<()>
```

### `WebSocket::send_text`

```rust
pub async fn send_text(&self, text: &str) -> crate::Result<()>
```

### `WebSocket::disconnect`

```rust
pub async fn disconnect(&self) -> crate::Result<()>
```

## Types

### `ConnectionConfig`

```rust
pub struct ConnectionConfig {
#[serde(skip_serializing_if = "Option::is_none")]
pub read_buffer_size: Option<usize>,
#[serde(skip_serializing_if = "Option::is_none")]
pub write_buffer_size: Option<usize>,
#[serde(skip_serializing_if = "Option::is_none")]
pub max_write_buffer_size: Option<usize>,
#[serde(skip_serializing_if = "Option::is_none")]
pub max_message_size: Option<MessageLimit>,
#[serde(skip_serializing_if = "Option::is_none")]
pub max_frame_size: Option<MessageLimit>,
#[serde(skip_serializing_if = "Option::is_none")]
pub accept_unmasked_frames: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub headers: Option<Vec<(String, String)>>,
}
```

### `MessageLimit`

```rust
pub enum MessageLimit {
Bytes(usize),
None(&'static str),
}
```

### `CloseFrame`

```rust
pub struct CloseFrame {
pub code: u16,
pub reason: String,
}
```

### `Message`

```rust
pub enum Message {
Text { data: String },
Binary { data: Vec<u8> },
Ping { data: Vec<u8> },
Pong { data: Vec<u8> },
Close { data: Option<CloseFrame> },
}
```

### `WebSocket`

```rust
pub struct WebSocket {
id: u32,
_messages: Channel<Message>,
}
```
