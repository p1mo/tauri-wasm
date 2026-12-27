---
title: NFC
description: "Scan and write NFC tags. Mobile only. A desktop build cannot register the plugin. The end-to-end call is soft."
sidebar:
  order: 14
---

Scan and write NFC tags. Mobile only. A desktop build cannot register the plugin. The end-to-end call is soft.

Import `tauri_wasm_rs::plugin::nfc`. Feature `nfc`. Android, iOS. End-to-end: called, and a failure does not fail the run.

```rust
let on = tauri_wasm_rs::plugin::nfc::is_available().await?;
```

## Commands

- `plugin:nfc|scan`
- `plugin:nfc|write`
- `plugin:nfc|is_available`

## Functions

### `scan`

```rust
pub async fn scan(kind: &ScanKind, options: &ScanOptions) -> crate::Result<serde_json::Value>
```

### `write`

```rust
pub async fn write(records: &[Record], kind: Option<&ScanKind>) -> crate::Result<()>
```

### `is_available`

```rust
pub async fn is_available() -> crate::Result<bool>
```

## Types

### `RTD_TEXT`

```rust
pub const RTD_TEXT: [u8; 1] = [0x54];
```

### `RTD_URI`

```rust
pub const RTD_URI: [u8; 1] = [0x55];
```

### `TypeNameFormat`

`#[repr(u8)]`

```rust
pub enum TypeNameFormat {
Empty = 0,
NfcWellKnown = 1,
Media = 2,
AbsoluteUri = 3,
NfcExternal = 4,
Unknown = 5,
Unchanged = 6,
}
```

### `Record`

```rust
pub struct Record {
pub format: TypeNameFormat,
pub kind: Vec<u8>,
pub id: Vec<u8>,
pub payload: Vec<u8>,
}
```

### `UriFilter`

```rust
pub struct UriFilter {
#[serde(skip_serializing_if = "Option::is_none")]
pub scheme: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub host: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub path_prefix: Option<String>,
}
```

### `TagFilter`

```rust
pub struct TagFilter {
#[serde(skip_serializing_if = "Option::is_none")]
pub mime_type: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub uri: Option<UriFilter>,
/// Android tech lists. Each inner list is a conjunction; lists are alternatives.
#[serde(rename = "techLists", skip_serializing_if = "Option::is_none")]
pub tech_lists: Option<Vec<Vec<String>>>,
}
```

### `ScanKind`

```rust
pub enum ScanKind {
Tag(TagFilter),
Ndef(TagFilter),
}
```

### `ScanOptions`

```rust
pub struct ScanOptions {
pub keep_session_alive: bool,
pub message: Option<String>,
pub success_message: Option<String>,
}
```
