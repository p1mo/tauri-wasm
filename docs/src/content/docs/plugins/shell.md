---
title: Shell and opener
description: Run a program, spawn a sidecar, or open a path.
---

## Shell

Feature: `shell`. The host capability has to allow the program name and the arguments.

```rust
use tauri_wasm_rs::plugin::shell::Command;

let output = Command::new("echo", ["hello"]).execute().await?;
assert_eq!(output.code, Some(0));

let child = Command::sidecar("bin", ["--flag"]).spawn(|event| {
    let _ = event;
}).await?;
child.write(&"hi").await?;
child.kill().await?;
```

`execute` waits and returns `Output` (`code`, `signal`, `stdout`, `stderr`). `spawn` returns a `Child` and a channel of events. `kill` sends `plugin:shell|kill` with `cmd: "killChild"`.

`shell::open(path, with)` opens a path with an optional program. That is not the opener plugin.

## Opener

Feature: `opener`.

```rust
use tauri_wasm_rs::plugin::opener;

opener::open_url("https://example.test", None).await?;
opener::open_path("/tmp/notes.txt", Some("xdg-open")).await?;
opener::reveal_item_in_dir(&["/tmp/notes.txt"]).await?;
```
