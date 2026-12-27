---
title: Dialog
description: "Native message, ask, confirm, open, and save dialogs. The end-to-end app does not call them, because they block until a person clicks."
sidebar:
  order: 7
---

Native message, ask, confirm, open, and save dialogs. The end-to-end app does not call them, because they block until a person clicks.

Import `tauri_wasm_rs::plugin::dialog`. Feature `dialog`. Linux, macOS, Windows, Android, iOS. End-to-end: not called.

```rust
use tauri_wasm_rs::plugin::dialog::{self, MessageOptions};

dialog::message("Saved.", &MessageOptions::default()).await?;
```

## Commands

- `plugin:dialog|open`
- `plugin:dialog|save`
- `plugin:dialog|message`

## Functions

### `MessageButtons::ok`

```rust
pub fn ok() -> Self
```

### `MessageButtons::ok_cancel`

```rust
pub fn ok_cancel() -> Self
```

### `MessageButtons::yes_no`

```rust
pub fn yes_no() -> Self
```

### `MessageButtons::yes_no_cancel`

```rust
pub fn yes_no_cancel() -> Self
```

### `MessageButtons::ok_custom`

```rust
pub fn ok_custom(ok: impl Into<String>) -> Self
```

### `MessageButtons::ok_cancel_custom`

```rust
pub fn ok_cancel_custom(ok: impl Into<String>, cancel: impl Into<String>) -> Self
```

### `MessageButtons::yes_no_cancel_custom`

```rust
pub fn yes_no_cancel_custom( yes: impl Into<String>, no: impl Into<String>, cancel: impl Into<String>, ) -> Self
```

### `open`

```rust
pub async fn open(options: &OpenDialogOptions) -> crate::Result<Option<FilePath>>
```

### `save`

```rust
pub async fn save(options: &SaveDialogOptions) -> crate::Result<Option<String>>
```

### `message`

Shows a message dialog. The result is `Yes`, `No`, `Ok`, `Cancel`, or a custom label.

```rust
pub async fn message(text: &str, options: &MessageOptions) -> crate::Result<String>
```

### `ask`

Yes/No dialog. `ok_label` defaults to `Yes` and `cancel_label` to `No`.

```rust
pub async fn ask( text: &str, title: Option<&str>, kind: Option<&str>, ok_label: Option<&str>, cancel_label: Option<&str>, ) -> crate::Result<bool>
```

### `confirm`

Ok/Cancel dialog. `ok_label` defaults to `Ok` and `cancel_label` to `Cancel`.

```rust
pub async fn confirm( text: &str, title: Option<&str>, kind: Option<&str>, ok_label: Option<&str>, cancel_label: Option<&str>, ) -> crate::Result<bool>
```

## Types

### `DialogFilter`

```rust
pub struct DialogFilter {
pub name: String,
pub extensions: Vec<String>,
}
```

### `OpenDialogOptions`

```rust
pub struct OpenDialogOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub title: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub filters: Option<Vec<DialogFilter>>,
#[serde(skip_serializing_if = "Option::is_none")]
pub default_path: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub multiple: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub directory: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub recursive: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub can_create_directories: Option<bool>,
/// `document`, `media`, `image`, or `video`. Mobile only.
#[serde(skip_serializing_if = "Option::is_none")]
pub picker_mode: Option<String>,
/// `copy` or `scoped`.
#[serde(skip_serializing_if = "Option::is_none")]
pub file_access_mode: Option<String>,
}
```

### `SaveDialogOptions`

```rust
pub struct SaveDialogOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub title: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub filters: Option<Vec<DialogFilter>>,
#[serde(skip_serializing_if = "Option::is_none")]
pub default_path: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub can_create_directories: Option<bool>,
}
```

### `FilePath`

One path, or several when `multiple` is set. `None` means the user cancelled.

```rust
pub enum FilePath {
One(String),
Many(Vec<String>),
}
```

### `MessageButtons`

Buttons accepted by [`message`]. Preset names or the custom shapes the Rust side expects.

```rust
pub enum MessageButtons {
Preset(String),
Custom(Value),
}
```

### `MessageOptions`

```rust
pub struct MessageOptions {
pub title: Option<String>,
/// `info`, `warning`, or `error`.
pub kind: Option<String>,
pub buttons: Option<MessageButtons>,
}
```
