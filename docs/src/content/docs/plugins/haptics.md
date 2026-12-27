---
title: Haptics
description: "Impact, notification, and selection feedback. Desktop methods return ok and do nothing. The end-to-end call is soft."
sidebar:
  order: 11
---

Impact, notification, and selection feedback. Desktop methods return ok and do nothing. The end-to-end call is soft.

Import `tauri_wasm_rs::plugin::haptics`. Feature `haptics`. Android, iOS. End-to-end: called, and a failure does not fail the run.

```rust
tauri_wasm_rs::plugin::haptics::selection_feedback().await?;
```

## Commands

- `plugin:haptics|vibrate`
- `plugin:haptics|impact_feedback`
- `plugin:haptics|notification_feedback`
- `plugin:haptics|selection_feedback`

## Functions

### `vibrate`

```rust
pub async fn vibrate(duration: u64) -> crate::Result<Value>
```

### `impact_feedback`

```rust
pub async fn impact_feedback(style: &str) -> crate::Result<Value>
```

### `notification_feedback`

```rust
pub async fn notification_feedback(kind: &str) -> crate::Result<Value>
```

### `selection_feedback`

```rust
pub async fn selection_feedback() -> crate::Result<Value>
```
