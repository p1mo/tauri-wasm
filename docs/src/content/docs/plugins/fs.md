---
title: Filesystem
description: "Scoped files. write_file and write_text_file send a raw byte body."
sidebar:
  order: 8
---

Scoped files. `write_file` and `write_text_file` send a raw byte body.

Import `tauri_wasm_rs::plugin::fs`. Feature `fs`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::fs::{self, WriteFileOptions};
use tauri_wasm_rs::BaseDirectory;

let options = WriteFileOptions {
    create: Some(true),
    base_dir: Some(BaseDirectory::AppData),
    ..WriteFileOptions::default()
};
fs::write_text_file("note.txt", "hello", Some(&options)).await?;
let text = fs::read_text_file("note.txt", Some(BaseDirectory::AppData)).await?;
```

## Commands

- `plugin:fs|read`
- `plugin:fs|read returned a short buffer`
- `plugin:fs|seek`
- `plugin:fs|fstat`
- `plugin:fs|ftruncate`
- `plugin:fs|write`
- `plugin:fs|create`
- `plugin:fs|open`
- `plugin:fs|copy_file`
- `plugin:fs|mkdir`
- `plugin:fs|read_dir`
- `plugin:fs|read_file`
- `plugin:fs|read_text_file`
- `plugin:fs|read_text_file_lines`
- `plugin:fs|read_text_file_lines_next`
- `plugin:fs|remove`
- `plugin:fs|rename`
- `plugin:fs|stat`
- `plugin:fs|lstat`
- `plugin:fs|truncate`
- `plugin:fs|write_file`
- `plugin:fs|write_text_file`
- `plugin:fs|exists`
- `plugin:fs|size`
- `plugin:fs|watch`
- `plugin:fs|start_accessing_security_scoped_resource`
- `plugin:fs|stop_accessing_security_scoped_resource`

## Functions

### `FileHandle::rid`

```rust
pub fn rid(&self) -> u32
```

### `FileHandle::read`

Reads up to `len` bytes. `None` is end of file.

```rust
pub async fn read(&self, len: usize) -> crate::Result<Option<Vec<u8>>>
```

### `FileHandle::seek`

```rust
pub async fn seek(&self, offset: i64, whence: SeekMode) -> crate::Result<u64>
```

### `FileHandle::stat`

```rust
pub async fn stat(&self) -> crate::Result<FileInfo>
```

### `FileHandle::truncate`

```rust
pub async fn truncate(&self, len: Option<u64>) -> crate::Result<()>
```

### `FileHandle::write`

```rust
pub async fn write(&self, data: &[u8]) -> crate::Result<u64>
```

### `FileHandle::close`

```rust
pub async fn close(self) -> crate::Result<()>
```

### `create`

```rust
pub async fn create(path: &str, options: Option<&BaseOptions>) -> crate::Result<FileHandle>
```

### `open`

```rust
pub async fn open(path: &str, options: Option<&OpenOptions>) -> crate::Result<FileHandle>
```

### `copy_file`

```rust
pub async fn copy_file( from_path: &str, to_path: &str, from_base: Option<BaseDirectory>, to_base: Option<BaseDirectory>, ) -> crate::Result<()>
```

### `mkdir`

```rust
pub async fn mkdir( path: &str, recursive: bool, base_dir: Option<BaseDirectory>, ) -> crate::Result<()>
```

### `read_dir`

```rust
pub async fn read_dir(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<Vec<DirEntry>>
```

### `read_file`

```rust
pub async fn read_file(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<Vec<u8>>
```

### `read_text_file`

```rust
pub async fn read_text_file(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<String>
```

### `read_text_file_lines`

Reads every line. The file resource is closed when the iterator finishes or this future is dropped after the last line.

```rust
pub async fn read_text_file_lines( path: &str, base_dir: Option<BaseDirectory>, ) -> crate::Result<Vec<String>>
```

### `remove`

```rust
pub async fn remove( path: &str, recursive: bool, base_dir: Option<BaseDirectory>, ) -> crate::Result<()>
```

### `rename`

```rust
pub async fn rename( old_path: &str, new_path: &str, old_base: Option<BaseDirectory>, new_base: Option<BaseDirectory>, ) -> crate::Result<()>
```

### `stat`

```rust
pub async fn stat(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<FileInfo>
```

### `lstat`

```rust
pub async fn lstat(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<FileInfo>
```

### `truncate`

```rust
pub async fn truncate(path: &str, len: u64, base_dir: Option<BaseDirectory>) -> crate::Result<()>
```

### `write_file`

```rust
pub async fn write_file( path: &str, data: &[u8], options: Option<&WriteFileOptions>, ) -> crate::Result<()>
```

### `write_text_file`

```rust
pub async fn write_text_file( path: &str, data: &str, options: Option<&WriteFileOptions>, ) -> crate::Result<()>
```

### `exists`

```rust
pub async fn exists(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<bool>
```

### `size`

```rust
pub async fn size(path: &str, base_dir: Option<BaseDirectory>) -> crate::Result<u64>
```

### `Watcher::rid`

```rust
pub fn rid(&self) -> u32
```

### `Watcher::close`

```rust
pub async fn close(self) -> crate::Result<()>
```

### `watch`

```rust
pub async fn watch<F>( paths: &[&str], options: &WatchOptions, mut on_event: F, ) -> crate::Result<Watcher> where F: FnMut(serde_json::Value) + 'static,
```

### `start_accessing_security_scoped_resource`

```rust
pub async fn start_accessing_security_scoped_resource(path: &str) -> crate::Result<()>
```

### `stop_accessing_security_scoped_resource`

```rust
pub async fn stop_accessing_security_scoped_resource(path: &str) -> crate::Result<()>
```

## Types

### `SeekMode`

`#[repr(u8)]`

```rust
pub enum SeekMode {
Start = 0,
Current = 1,
End = 2,
}
```

### `BaseOptions`

```rust
pub struct BaseOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub base_dir: Option<BaseDirectory>,
}
```

### `OpenOptions`

```rust
pub struct OpenOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub read: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub write: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub append: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub truncate: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub create: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub create_new: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub mode: Option<u32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub base_dir: Option<BaseDirectory>,
}
```

### `WriteFileOptions`

```rust
pub struct WriteFileOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub append: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub create: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub create_new: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub mode: Option<u32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub base_dir: Option<BaseDirectory>,
}
```

### `FileInfo`

```rust
pub struct FileInfo {
pub is_file: bool,
pub is_directory: bool,
pub is_symlink: bool,
pub size: u64,
pub mtime: Option<u64>,
pub atime: Option<u64>,
pub birthtime: Option<u64>,
pub readonly: bool,
pub file_attributes: Option<u32>,
pub dev: Option<u64>,
pub ino: Option<u64>,
pub mode: Option<u32>,
pub nlink: Option<u64>,
pub uid: Option<u32>,
pub gid: Option<u32>,
pub rdev: Option<u64>,
pub blksize: Option<u64>,
pub blocks: Option<u64>,
}
```

### `DirEntry`

```rust
pub struct DirEntry {
pub name: String,
pub is_directory: bool,
pub is_file: bool,
pub is_symlink: bool,
}
```

### `WatchOptions`

```rust
pub struct WatchOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub recursive: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub base_dir: Option<BaseDirectory>,
/// Debounce window in milliseconds. Omit it for `watchImmediate` behavior by passing `None`.
#[serde(skip_serializing_if = "Option::is_none")]
pub delay_ms: Option<u64>,
}
```

### `FileHandle`

```rust
pub struct FileHandle {
resource: Resource,
}
```

### `Watcher`

```rust
pub struct Watcher {
resource: Resource,
_events: Channel<serde_json::Value>,
}
```
