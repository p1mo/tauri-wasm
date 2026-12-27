---
title: Notification
description: "OS notifications through plugin:notification|notify, not the browser API."
sidebar:
  order: 15
---

OS notifications through `plugin:notification|notify`, not the browser API.

Import `tauri_wasm_rs::plugin::notification`. Feature `notification`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::notification::{self, NotificationOptions};

let mut options = NotificationOptions::new("tauri-wasm");
options.body = Some("Hello".into());
notification::send(&options).await?;
```

## Commands

- `plugin:notification|is_permission_granted`
- `plugin:notification|request_permission`
- `plugin:notification|notify`
- `plugin:notification|register_action_types`
- `plugin:notification|get_pending`
- `plugin:notification|cancel`
- `plugin:notification|get_active`
- `plugin:notification|remove_active`
- `plugin:notification|create_channel`
- `plugin:notification|delete_channel`
- `plugin:notification|list_channels`

## Functions

### `Schedule::at`

```rust
pub fn at(date: impl Into<String>, repeating: bool, allow_while_idle: bool) -> Self
```

### `Schedule::every`

```rust
pub fn every(interval: impl Into<String>, count: u32, allow_while_idle: bool) -> Self
```

### `NotificationOptions::new`

```rust
pub fn new(title: impl Into<String>) -> Self
```

### `is_permission_granted`

```rust
pub async fn is_permission_granted() -> crate::Result<bool>
```

### `request_permission`

```rust
pub async fn request_permission() -> crate::Result<String>
```

### `send`

```rust
pub async fn send(options: &NotificationOptions) -> crate::Result<()>
```

### `register_action_types`

```rust
pub async fn register_action_types(types: &[ActionType]) -> crate::Result<()>
```

### `pending`

```rust
pub async fn pending() -> crate::Result<Vec<Value>>
```

### `cancel`

```rust
pub async fn cancel(ids: &[i32]) -> crate::Result<()>
```

### `cancel_all`

```rust
pub async fn cancel_all() -> crate::Result<()>
```

### `active`

```rust
pub async fn active() -> crate::Result<Vec<Value>>
```

### `remove_active`

```rust
pub async fn remove_active(notifications: &[Value]) -> crate::Result<()>
```

### `remove_all_active`

```rust
pub async fn remove_all_active() -> crate::Result<()>
```

### `create_channel`

```rust
pub async fn create_channel(channel: &Channel) -> crate::Result<()>
```

### `remove_channel`

```rust
pub async fn remove_channel(id: &str) -> crate::Result<()>
```

### `channels`

```rust
pub async fn channels() -> crate::Result<Vec<Value>>
```

### `on_notification`

```rust
pub async fn on_notification<F>(handler: F) -> crate::Result<PluginListener<Value>> where F: FnMut(Value) + 'static,
```

### `on_action`

```rust
pub async fn on_action<F>(handler: F) -> crate::Result<PluginListener<Value>> where F: FnMut(Value) + 'static,
```

## Types

### `Importance`

`#[repr(i32)]`

```rust
pub enum Importance {
None = 0,
Min = 1,
Low = 2,
Default = 3,
High = 4,
}
```

### `Visibility`

`#[repr(i32)]`

```rust
pub enum Visibility {
Secret = -1,
Private = 0,
Public = 1,
}
```

### `ScheduleAt`

```rust
pub struct ScheduleAt {
pub date: String,
pub repeating: bool,
pub allow_while_idle: bool,
}
```

### `ScheduleInterval`

```rust
pub struct ScheduleInterval {
#[serde(skip_serializing_if = "Option::is_none")]
pub year: Option<i32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub month: Option<i32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub day: Option<i32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub weekday: Option<i32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub hour: Option<i32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub minute: Option<i32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub second: Option<i32>,
}
```

### `ScheduleEvery`

```rust
pub struct ScheduleEvery {
pub interval: String,
pub count: u32,
pub allow_while_idle: bool,
}
```

### `Schedule`

```rust
pub struct Schedule {
#[serde(skip_serializing_if = "Option::is_none")]
pub at: Option<ScheduleAt>,
#[serde(skip_serializing_if = "Option::is_none")]
pub interval: Option<ScheduleIntervalBody>,
#[serde(skip_serializing_if = "Option::is_none")]
pub every: Option<ScheduleEvery>,
}
```

### `ScheduleIntervalBody`

```rust
pub struct ScheduleIntervalBody {
pub interval: ScheduleInterval,
pub allow_while_idle: bool,
}
```

### `NotificationOptions`

```rust
pub struct NotificationOptions {
pub title: String,
#[serde(skip_serializing_if = "Option::is_none")]
pub id: Option<i32>,
#[serde(skip_serializing_if = "Option::is_none")]
pub channel_id: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub body: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub schedule: Option<Schedule>,
#[serde(skip_serializing_if = "Option::is_none")]
pub large_body: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub summary: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub action_type_id: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub group: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub group_summary: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub sound: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub inbox_lines: Option<Vec<String>>,
#[serde(skip_serializing_if = "Option::is_none")]
pub icon: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub large_icon: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub icon_color: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub extra: Option<Value>,
#[serde(skip_serializing_if = "Option::is_none")]
pub ongoing: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub auto_cancel: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub silent: Option<bool>,
}
```

### `Action`

```rust
pub struct Action {
pub id: String,
pub title: String,
#[serde(skip_serializing_if = "Option::is_none")]
pub requires_authentication: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub foreground: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub destructive: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub input: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub input_button_title: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub input_placeholder: Option<String>,
}
```

### `ActionType`

```rust
pub struct ActionType {
pub id: String,
pub actions: Vec<Action>,
}
```

### `Channel`

```rust
pub struct Channel {
pub id: String,
pub name: String,
#[serde(skip_serializing_if = "Option::is_none")]
pub description: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub sound: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub lights: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub light_color: Option<String>,
#[serde(skip_serializing_if = "Option::is_none")]
pub vibration: Option<bool>,
#[serde(skip_serializing_if = "Option::is_none")]
pub importance: Option<Importance>,
#[serde(skip_serializing_if = "Option::is_none")]
pub visibility: Option<Visibility>,
}
```
