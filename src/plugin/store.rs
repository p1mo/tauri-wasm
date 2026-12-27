//! Persistent JSON key-value store.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::event::{Event, Unlisten};
use crate::ipc::{self, Resource};

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defaults: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_save: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serialize_fn_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deserialize_fn_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_new: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_defaults: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReloadOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore_defaults: Option<bool>,
}

#[derive(Deserialize)]
struct ChangePayload<T> {
    #[serde(rename = "resourceId")]
    resource_id: Option<u32>,
    key: String,
    value: Option<T>,
    exists: bool,
}

pub struct Store {
    resource: Resource,
}

impl Store {
    pub fn rid(&self) -> u32 {
        self.resource.rid()
    }

    pub async fn load(path: &str, options: Option<&StoreOptions>) -> crate::Result<Self> {
        #[derive(Serialize)]
        struct Args<'a> {
            path: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            options: Option<&'a StoreOptions>,
        }
        let rid: f64 = ipc::invoke("plugin:store|load", &Args { path, options }).await?;
        Ok(Self {
            resource: Resource::from_rid(rid as u32),
        })
    }

    pub async fn get_store(path: &str) -> crate::Result<Option<Self>> {
        #[derive(Serialize)]
        struct Args<'a> {
            path: &'a str,
        }
        let rid: Option<f64> = ipc::invoke("plugin:store|get_store", &Args { path }).await?;
        Ok(rid.map(|rid| Self {
            resource: Resource::from_rid(rid as u32),
        }))
    }

    pub async fn set<T: Serialize>(&self, key: &str, value: &T) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a, T> {
            rid: u32,
            key: &'a str,
            value: &'a T,
        }
        ipc::invoke_void(
            "plugin:store|set",
            &Args {
                rid: self.rid(),
                key,
                value,
            },
        )
        .await
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> crate::Result<Option<T>> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            key: &'a str,
        }
        let (value, exists): (Option<T>, bool) = ipc::invoke(
            "plugin:store|get",
            &Args {
                rid: self.rid(),
                key,
            },
        )
        .await?;
        Ok(if exists { value } else { None })
    }

    pub async fn has(&self, key: &str) -> crate::Result<bool> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            key: &'a str,
        }
        ipc::invoke(
            "plugin:store|has",
            &Args {
                rid: self.rid(),
                key,
            },
        )
        .await
    }

    pub async fn delete(&self, key: &str) -> crate::Result<bool> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            key: &'a str,
        }
        ipc::invoke(
            "plugin:store|delete",
            &Args {
                rid: self.rid(),
                key,
            },
        )
        .await
    }

    pub async fn clear(&self) -> crate::Result<()> {
        self.rid_void("plugin:store|clear").await
    }

    pub async fn reset(&self) -> crate::Result<()> {
        self.rid_void("plugin:store|reset").await
    }

    pub async fn keys(&self) -> crate::Result<Vec<String>> {
        self.rid_cmd("plugin:store|keys").await
    }

    pub async fn values<T: DeserializeOwned>(&self) -> crate::Result<Vec<T>> {
        self.rid_cmd("plugin:store|values").await
    }

    pub async fn entries<T: DeserializeOwned>(&self) -> crate::Result<Vec<(String, T)>> {
        self.rid_cmd("plugin:store|entries").await
    }

    pub async fn length(&self) -> crate::Result<usize> {
        self.rid_cmd("plugin:store|length").await
    }

    pub async fn reload(&self, options: Option<&ReloadOptions>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            rid: u32,
            #[serde(flatten)]
            options: Option<&'a ReloadOptions>,
        }
        ipc::invoke_void(
            "plugin:store|reload",
            &Args {
                rid: self.rid(),
                options,
            },
        )
        .await
    }

    pub async fn save(&self) -> crate::Result<()> {
        self.rid_void("plugin:store|save").await
    }

    pub async fn close(self) -> crate::Result<()> {
        self.resource.close().await
    }

    pub async fn on_change<T, F>(&self, mut handler: F) -> crate::Result<Unlisten>
    where
        T: DeserializeOwned + 'static,
        F: FnMut(String, Option<T>) + 'static,
    {
        let rid = self.rid();
        crate::api::event::listen("store://change", move |event: Event<ChangePayload<T>>| {
            if event.payload.resource_id == Some(rid) {
                let value = if event.payload.exists {
                    event.payload.value
                } else {
                    None
                };
                handler(event.payload.key, value);
            }
        })
        .await
    }

    async fn rid_void(&self, cmd: &str) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke_void(cmd, &Args { rid: self.rid() }).await
    }

    async fn rid_cmd<T: DeserializeOwned>(&self, cmd: &str) -> crate::Result<T> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke(cmd, &Args { rid: self.rid() }).await
    }
}

pub async fn load(path: &str, options: Option<&StoreOptions>) -> crate::Result<Store> {
    Store::load(path, options).await
}

pub async fn get_store(path: &str) -> crate::Result<Option<Store>> {
    Store::get_store(path).await
}
