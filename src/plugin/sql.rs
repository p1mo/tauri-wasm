//! SQL connection pools (`sqlite:`, `postgres:`, `mysql:`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_create: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryResult {
    pub rows_affected: u64,
    pub last_insert_id: i64,
}

pub struct Database {
    path: String,
}

impl Database {
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Binds a path without connecting. The first query opens the pool.
    pub fn get(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }

    pub async fn load(path: &str, options: Option<&LoadOptions>) -> crate::Result<Self> {
        #[derive(Serialize)]
        struct Args<'a> {
            db: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            options: Option<&'a LoadOptions>,
        }
        let path: String =
            crate::ipc::invoke("plugin:sql|load", &Args { db: path, options }).await?;
        Ok(Self { path })
    }

    pub async fn execute(&self, query: &str, values: &[Value]) -> crate::Result<QueryResult> {
        #[derive(Serialize)]
        struct Args<'a> {
            db: &'a str,
            query: &'a str,
            values: &'a [Value],
        }
        let (rows_affected, last_insert_id): (u64, i64) = crate::ipc::invoke(
            "plugin:sql|execute",
            &Args {
                db: &self.path,
                query,
                values,
            },
        )
        .await?;
        Ok(QueryResult {
            rows_affected,
            last_insert_id,
        })
    }

    pub async fn select<T: serde::de::DeserializeOwned>(
        &self,
        query: &str,
        values: &[Value],
    ) -> crate::Result<T> {
        #[derive(Serialize)]
        struct Args<'a> {
            db: &'a str,
            query: &'a str,
            values: &'a [Value],
        }
        crate::ipc::invoke(
            "plugin:sql|select",
            &Args {
                db: &self.path,
                query,
                values,
            },
        )
        .await
    }

    pub async fn close(&self) -> crate::Result<bool> {
        #[derive(Serialize)]
        struct Args<'a> {
            db: &'a str,
        }
        crate::ipc::invoke("plugin:sql|close", &Args { db: &self.path }).await
    }
}
