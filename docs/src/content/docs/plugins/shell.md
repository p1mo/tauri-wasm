---
title: Shell
description: "program is the command name in the shell scope, not a raw path."
sidebar:
  order: 20
---

`program` is the command name in the shell scope, not a raw path.

Import `tauri_wasm_rs::plugin::shell`. Feature `shell`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::shell::Command;

let output = Command::new("echo", ["tauri-wasm"]).execute().await?;
```

## Commands

- `plugin:shell|execute`
- `plugin:shell|spawn`
- `plugin:shell|stdin_write`
- `plugin:shell|kill`
- `plugin:shell|open`

## Functions

### `SpawnOptions::sidecar`

```rust
pub fn sidecar() -> Self
```

### `Command::new`

```rust
pub fn new( program: impl Into<String>, args: impl IntoIterator<Item = impl Into<String>>, ) -> Self
```

### `Command::sidecar`

```rust
pub fn sidecar( program: impl Into<String>, args: impl IntoIterator<Item = impl Into<String>>, ) -> Self
```

### `Command::options`

```rust
pub fn options(mut self, options: SpawnOptions) -> Self
```

### `Command::execute`

```rust
pub async fn execute(&self) -> crate::Result<Output>
```

### `Command::spawn`

```rust
pub async fn spawn<F>(self, mut on_event: F) -> crate::Result<Child> where F: FnMut(Value) + 'static,
```

### `Child::write`

```rust
pub async fn write<B: Serialize>(&self, buffer: &B) -> crate::Result<()>
```

### `Child::kill`

```rust
pub async fn kill(self) -> crate::Result<()>
```

### `open`

```rust
pub async fn open(path: &str, open_with: Option<&str>) -> crate::Result<()>
```

## Types

### `SpawnOptions`

```rust
pub struct SpawnOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub cwd: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub env: Option<BTreeMap<String, String>>,
#[serde(skip_serializing_if = "Option::is_none")]
pub encoding: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub process_group: Option<bool>,
#[serde(skip_serializing_if = "is_false")]
pub sidecar: bool,
}
```

### `Output`

```rust
pub struct Output {
pub code: Option<i32>,
pub signal: Option<i32>,
pub stdout: Value,
pub stderr: Value,
}
```

### `Command`

```rust
pub struct Command {
program: String,
args: Vec<String>,
options: SpawnOptions,
}
```

### `Child`

```rust
pub struct Child {
pub pid: u32,
_events: Channel<Value>,
}
```
