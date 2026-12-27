---
title: HTTP, upload, and websocket
description: Backend HTTP, file upload, and websockets. None of these are subject to page CORS.
---

## HTTP

Feature: `http`.

The request is sent by the Rust side. The body is raw bytes. A `client-config` header carries method, URL, and timeouts as JSON.

```rust
use tauri_wasm_rs::plugin::http::{self, Request};

let response = http::fetch(&Request::get("https://example.test/hi")).await?;
assert_eq!(response.status, 200);
let text = response.text().await?;
```

`bytes()` reads `plugin:http|fetch_read_body` until the chunk's last byte is `1`. `json()` parses that body. `cancel`, or dropping a response you never finished, calls `plugin:http|fetch_cancel_body`.

`Request` also takes headers, `max_redirections`, `connect_timeout`, `proxy`, and `danger` (invalid certs / hostnames).

## Upload

Feature: `upload`.

```rust
use tauri_wasm_rs::plugin::upload::{self, HttpMethod};

upload::upload(
    "https://example.test/files",
    "notes.txt",
    &[],
    HttpMethod::Put,
    |progress| { let _ = progress; },
).await?;
```

`download` writes a URL to disk. Both take a progress channel. Methods are `POST`, `PUT`, and `PATCH`.

## Websocket

Feature: `websocket`.

```rust
use tauri_wasm_rs::plugin::websocket::{self, Message};

let socket = websocket::connect("wss://example.test/ws", None, |message| {
    let _ = message;
}).await?;
socket.send_text("ping").await?;
socket.send(&Message::binary(vec![1, 2, 3])).await?;
socket.disconnect().await?;
```

`connect` returns an id from `plugin:websocket|connect`. `send` and `disconnect` both go through `plugin:websocket|send`. Disconnect is a close frame with code 1000.
