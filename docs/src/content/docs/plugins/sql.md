---
title: SQL
description: "SQLite, Postgres, and MySQL pools. execute returns QueryResult (rows_affected, last_insert_id)."
sidebar:
  order: 21
---

SQLite, Postgres, and MySQL pools. `execute` returns `QueryResult` (`rows_affected`, `last_insert_id`).

Import `tauri_wasm_rs::plugin::sql`. Feature `sql`. Linux, macOS, Windows, Android, iOS. End-to-end: the real app must pass.

```rust
use tauri_wasm_rs::plugin::sql::{Database, LoadOptions};

let db = Database::load("sqlite:example.db", Some(&LoadOptions { auto_create: Some(true) })).await?;
db.execute("create table if not exists items (n integer)", &[]).await?;
```

## Commands

- `plugin:sql|load`
- `plugin:sql|execute`
- `plugin:sql|select`
- `plugin:sql|close`

## Functions

### `Database::path`

```rust
pub fn path(&self) -> &str
```

### `Database::get`

Binds a path without connecting. The first query opens the pool.

```rust
pub fn get(path: impl Into<String>) -> Self
```

### `Database::load`

```rust
pub async fn load(path: &str, options: Option<&LoadOptions>) -> crate::Result<Self>
```

### `Database::execute`

```rust
pub async fn execute(&self, query: &str, values: &[Value]) -> crate::Result<QueryResult>
```

### `Database::select`

```rust
pub async fn select<T: serde::de::DeserializeOwned>( &self, query: &str, values: &[Value], ) -> crate::Result<T>
```

### `Database::close`

```rust
pub async fn close(&self) -> crate::Result<bool>
```

## Types

### `LoadOptions`

```rust
pub struct LoadOptions {
#[serde(skip_serializing_if = "Option::is_none")]
pub auto_create: Option<bool>,
}
```

### `QueryResult`

```rust
pub struct QueryResult {
pub rows_affected: u64,
pub last_insert_id: i64,
}
```

### `Database`

```rust
pub struct Database {
path: String,
}
```
