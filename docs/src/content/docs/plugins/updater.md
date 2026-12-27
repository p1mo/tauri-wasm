---
title: Updater
description: Check for an update, download it, and install it.
---

Feature: `updater`. Desktop only.

```rust
use tauri_wasm_rs::plugin::updater::{self, CheckOptions};

let Some(mut update) = updater::check(Some(&CheckOptions {
    timeout: Some(30_000),
    ..CheckOptions::default()
})).await? else {
    return Ok(());
};

update.download(None, |event| { let _ = event; }).await?;
update.install(None).await?;
```

`check` returns `None` when the app is current. Otherwise you get the version, the release notes, the raw JSON, and a resource id.

`download` reports progress on a channel and stores a second resource id for the bytes. `install` requires that download. `download_and_install` does both in one command (`plugin:updater|download_and_install`). `InstallOptions.restart_after_install` restarts after a successful install.

`close` releases the update resource and any downloaded bytes.
