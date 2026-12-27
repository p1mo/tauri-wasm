---
title: Store
description: A JSON key-value file with a resource id.
---

Feature: `store` (also enables `event`).

```rust
use tauri_wasm_rs::plugin::store::Store;

let store = Store::load("settings.json", None).await?;
store.set("token", &"stored").await?;
let token: Option<String> = store.get("token").await?;
store.save().await?;
```

`load` returns a resource id. `get_store` returns `None` when that path is not loaded. `get` is the plugin's `(value, exists)` pair: `exists == false` becomes `None` even if a value was sent.

`keys`, `values`, `entries`, `length`, `has`, `delete`, `clear`, `reset`, and `reload` all take the same rid. `on_change` listens for `store://change` and filters by this store's resource id.

`close` calls `plugin:resources|close`. Unsaved changes follow the plugin's `auto_save` option, which you can set on `StoreOptions`.
