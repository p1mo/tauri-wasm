---
title: HTTP
description: "Requests from the Rust backend, so the webview CORS rules do not apply. The URL still has to be in the capability scope."
sidebar:
  order: 12
---

Requests from the Rust backend, so the webview CORS rules do not apply. The URL still has to be in the capability scope.

Import `tauri_wasm_rs::plugin::http`. Feature `http`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::http::{self, Request};

let response = http::fetch(&Request::get("http://127.0.0.1:17321/health")).await?;
let body = response.text().await?;
```

## Commands

- `plugin:http|fetch_read_body`
- `plugin:http|fetch_cancel_body`
- `plugin:http|fetch`
- `plugin:http|fetch did not return a resource id`
- `plugin:http|fetch_send`
- `plugin:http|fetch_cancel`

## Functions

### `Request::get`

```rust
pub fn get(url: &'a str) -> Self
```

### `Response::rid`

```rust
pub fn rid(&self) -> u32
```

### `Response::bytes`

```rust
pub async fn bytes(&self) -> crate::Result<Vec<u8>>
```

### `Response::text`

```rust
pub async fn text(&self) -> crate::Result<String>
```

### `Response::json`

```rust
pub async fn json<T: serde::de::DeserializeOwned>(&self) -> crate::Result<T>
```

### `Response::cancel`

```rust
pub async fn cancel(self) -> crate::Result<()>
```

### `fetch`

```rust
pub async fn fetch(request: &Request<'_>) -> crate::Result<Response>
```

## Types

### `ProxyConfig`

```rust
pub struct ProxyConfig {
pub url: String,
#[serde(skip_serializing_if = "Option::is_none")]
pub basic_auth: Option<BasicAuth>,
#[serde(skip_serializing_if = "Option::is_none")]
pub no_proxy: Option<String>,
}
```

### `BasicAuth`

```rust
pub struct BasicAuth {
pub username: String,
pub password: String,
}
```

### `Proxy`

```rust
pub struct Proxy {
#[serde(skip_serializing_if = "Option::is_none")]
pub all: Option<Value>,
#[serde(skip_serializing_if = "Option::is_none")]
pub http: Option<Value>,
#[serde(skip_serializing_if = "Option::is_none")]
pub https: Option<Value>,
}
```

### `Danger`

```rust
pub struct Danger {
#[serde(skip_serializing_if = "Option::is_none")]
pub accept_invalid_certs: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub accept_invalid_hostnames: Option<bool>,
}
```

### `Request`

```rust
pub struct Request<'a> {
pub method: &'a str,
pub url: &'a str,
pub headers: &'a [(String, String)],
pub body: &'a [u8],
pub max_redirections: Option<u32>,
pub connect_timeout: Option<u64>,
pub proxy: Option<&'a Proxy>,
pub danger: Option<&'a Danger>,
}
```

### `Response`

```rust
pub struct Response {
pub status: u16,
pub status_text: String,
pub url: String,
pub headers: Vec<(String, String)>,
rid: u32,
finished: Cell<bool>,
}
```
