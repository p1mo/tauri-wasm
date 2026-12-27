---
title: CLI
description: "Matches from the CLI plugin config in tauri.conf.json."
sidebar:
  order: 4
---

Matches from the CLI plugin config in `tauri.conf.json`.

Import `tauri_wasm_rs::plugin::cli`. Feature `cli`. Linux, macOS, Windows. End-to-end: the real app must pass.

```rust
let matches = tauri_wasm_rs::plugin::cli::get_matches().await?;
```

## Commands

- `plugin:cli|cli_matches`

## Functions

### `get_matches`

```rust
pub async fn get_matches() -> crate::Result<Value>
```
