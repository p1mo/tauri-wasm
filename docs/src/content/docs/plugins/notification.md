---
title: Notifications
description: Permission, channels, and scheduled notifications.
---

Feature: `notification`.

Sending a notification does **not** use the browser Notification API. It calls `plugin:notification|notify`.

```rust
use tauri_wasm_rs::plugin::notification::{self, NotificationOptions};

if !notification::is_permission_granted().await? {
    notification::request_permission().await?;
}
notification::send(&NotificationOptions::new("Build finished")).await?;
```

`request_permission` returns the permission string (`granted`, `denied`, …). `pending` and `active` list scheduled and visible notifications. `cancel` takes ids. `cancel_all` sends `plugin:notification|cancel` with no args, which the plugin treats as "all".

Android channels:

```rust
use tauri_wasm_rs::plugin::notification::{self, Channel};

notification::create_channel(&Channel {
    id: "builds".into(),
    name: "Builds".into(),
    description: Some("CI results".into()),
    sound: None,
    lights: None,
    light_color: None,
    vibration: None,
    importance: None,
    visibility: None,
}).await?;
```

`Channel` does not derive `Default`. Fill the optional fields with `None`, or only set `id` and `name` and leave the rest `None` as in the end-to-end test.

`register_action_types` registers buttons. `on_notification` and `on_action` are plugin listeners. `Schedule` on `NotificationOptions` supports an absolute time or a repeating interval.
