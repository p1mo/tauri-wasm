---
title: Filesystem
description: Read, write, and watch files inside the plugin scope.
---

Feature: `fs`.

Paths have to be allowed by the plugin scope. `BaseDirectory` selects the root; `None` means the path is absolute or already scoped.

```rust
use tauri_wasm_rs::plugin::fs;
use tauri_wasm_rs::BaseDirectory;

let text = fs::read_text_file("notes.txt", Some(BaseDirectory::AppData)).await?;
fs::write_text_file("notes.txt", "hello", None).await?;
let entries = fs::read_dir(".", Some(BaseDirectory::AppData)).await?;
```

`read_file` and `read_text_file` come back as bytes from `invoke`, not as a JSON string. `read` on a `FileHandle` is the guest-js framing: the body, then an 8-byte big-endian count. A count of 0 is end of file.

```rust
use tauri_wasm_rs::plugin::fs::{self, OpenOptions, SeekMode};

let file = fs::open("notes.txt", Some(&OpenOptions {
    read: Some(true),
    base_dir: Some(BaseDirectory::AppData),
    ..OpenOptions::default()
})).await?;

let chunk = file.read(1024).await?;
file.seek(0, SeekMode::Start).await?;
file.close().await?;
```

`watch` returns a `Watcher`. Dropping it does not stop the native watcher; call `close`. `start_accessing_security_scoped_resource` and `stop_accessing_security_scoped_resource` are the macOS security-scope pair.

`copy_file`, `rename`, `mkdir`, `remove`, `stat`, `lstat`, `exists`, `size`, and `truncate` take optional base directories so a relative path on each side can have its own root.
