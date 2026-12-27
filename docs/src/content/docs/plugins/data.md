---
title: SQL and stronghold
description: Database pools and the stronghold vault.
---

## SQL

Feature: `sql`. Paths look like `sqlite:demo.db`, `postgres:…`, or `mysql:…`.

```rust
use serde_json::json;
use tauri_wasm_rs::plugin::sql::Database;

let db = Database::load("sqlite:demo.db", None).await?;
let written = db.execute("insert into notes (body) values (?)", &[json!("hi")]).await?;
let rows: Vec<serde_json::Value> = db.select("select body from notes", &[]).await?;
db.close().await?;
```

`Database::get` only remembers the path. The pool opens on the first query. `execute` returns `rows_affected` and `last_insert_id`. `select` deserializes whatever the plugin sends, so the type parameter is yours.

## Stronghold

Feature: `stronghold`.

```rust
use tauri_wasm_rs::plugin::stronghold::{Location, Stronghold};

let hold = Stronghold::load("vault.hold", "password").await?;
let client = hold.create_client("app").await?;
let records = client.store();
records.insert("token", b"stored", None).await?;

let vault = client.vault("secrets");
let seed = Location::generic("secrets", "seed");
vault.generate_slip10_seed(&seed, Some(32)).await?;
hold.save().await?;
```

`load` calls `plugin:stronghold|initialize`. `unload` calls `destroy`. Store records and vault secrets are different commands (`save_store_record` versus `save_secret`). SLIP-10 and Ed25519 go through `plugin:stronghold|execute_procedure`.
