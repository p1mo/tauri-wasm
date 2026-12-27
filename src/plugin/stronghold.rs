//! Encrypted stronghold snapshots.

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Duration {
    pub secs: u64,
    pub nanos: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum Location {
    Generic { vault: String, record: String },
    Counter { vault: String, counter: usize },
}

impl Location {
    pub fn generic(vault: impl Into<String>, record: impl Into<String>) -> Self {
        Self::Generic {
            vault: vault.into(),
            record: record.into(),
        }
    }

    pub fn counter(vault: impl Into<String>, counter: usize) -> Self {
        Self::Counter {
            vault: vault.into(),
            counter,
        }
    }
}

pub struct Stronghold {
    path: String,
}

impl Stronghold {
    pub fn path(&self) -> &str {
        &self.path
    }

    pub async fn load(path: &str, password: &str) -> crate::Result<Self> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            password: &'a str,
        }
        crate::ipc::invoke_void(
            "plugin:stronghold|initialize",
            &Args {
                snapshot_path: path,
                password,
            },
        )
        .await?;
        Ok(Self {
            path: path.to_string(),
        })
    }

    pub async fn unload(&self) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
        }
        crate::ipc::invoke_void(
            "plugin:stronghold|destroy",
            &Args {
                snapshot_path: &self.path,
            },
        )
        .await
    }

    pub async fn load_client(&self, name: &str) -> crate::Result<Client> {
        self.client_cmd("plugin:stronghold|load_client", name).await
    }

    pub async fn create_client(&self, name: &str) -> crate::Result<Client> {
        self.client_cmd("plugin:stronghold|create_client", name)
            .await
    }

    pub async fn save(&self) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
        }
        crate::ipc::invoke_void(
            "plugin:stronghold|save",
            &Args {
                snapshot_path: &self.path,
            },
        )
        .await
    }

    async fn client_cmd(&self, cmd: &str, name: &str) -> crate::Result<Client> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            client: &'a str,
        }
        crate::ipc::invoke_void(
            cmd,
            &Args {
                snapshot_path: &self.path,
                client: name,
            },
        )
        .await?;
        Ok(Client {
            path: self.path.clone(),
            name: name.to_string(),
        })
    }
}

pub struct Client {
    path: String,
    name: String,
}

impl Client {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn store(&self) -> Store {
        Store {
            path: self.path.clone(),
            client: self.name.clone(),
        }
    }

    pub fn vault(&self, name: impl Into<String>) -> Vault {
        Vault {
            path: self.path.clone(),
            client: self.name.clone(),
            name: name.into(),
        }
    }
}

pub struct Store {
    path: String,
    client: String,
}

impl Store {
    pub async fn get(&self, key: &str) -> crate::Result<Option<Vec<u8>>> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            client: &'a str,
            key: &'a str,
        }
        crate::ipc::invoke(
            "plugin:stronghold|get_store_record",
            &Args {
                snapshot_path: &self.path,
                client: &self.client,
                key,
            },
        )
        .await
    }

    pub async fn insert(
        &self,
        key: &str,
        value: &[u8],
        lifetime: Option<&Duration>,
    ) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            client: &'a str,
            key: &'a str,
            value: &'a [u8],
            #[serde(skip_serializing_if = "Option::is_none")]
            lifetime: Option<&'a Duration>,
        }
        crate::ipc::invoke_void(
            "plugin:stronghold|save_store_record",
            &Args {
                snapshot_path: &self.path,
                client: &self.client,
                key,
                value,
                lifetime,
            },
        )
        .await
    }

    pub async fn remove(&self, key: &str) -> crate::Result<Option<Vec<u8>>> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            client: &'a str,
            key: &'a str,
        }
        crate::ipc::invoke(
            "plugin:stronghold|remove_store_record",
            &Args {
                snapshot_path: &self.path,
                client: &self.client,
                key,
            },
        )
        .await
    }
}

pub struct Vault {
    path: String,
    client: String,
    name: String,
}

impl Vault {
    pub async fn insert(&self, record_path: &str, secret: &[u8]) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            client: &'a str,
            vault: &'a str,
            #[serde(rename = "recordPath")]
            record_path: &'a str,
            secret: &'a [u8],
        }
        crate::ipc::invoke_void(
            "plugin:stronghold|save_secret",
            &Args {
                snapshot_path: &self.path,
                client: &self.client,
                vault: &self.name,
                record_path,
                secret,
            },
        )
        .await
    }

    pub async fn remove(&self, record_path: &str) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            client: &'a str,
            vault: &'a str,
            #[serde(rename = "recordPath")]
            record_path: &'a str,
        }
        crate::ipc::invoke_void(
            "plugin:stronghold|remove_secret",
            &Args {
                snapshot_path: &self.path,
                client: &self.client,
                vault: &self.name,
                record_path,
            },
        )
        .await
    }

    pub async fn generate_slip10_seed(
        &self,
        output: &Location,
        size_bytes: Option<usize>,
    ) -> crate::Result<Vec<u8>> {
        #[derive(Serialize)]
        struct Payload<'a> {
            output: &'a Location,
            #[serde(rename = "sizeBytes", skip_serializing_if = "Option::is_none")]
            size_bytes: Option<usize>,
        }
        self.procedure("SLIP10Generate", &Payload { output, size_bytes })
            .await
    }

    pub async fn derive_slip10(
        &self,
        chain: &[u32],
        source: &str,
        source_location: &Location,
        output: &Location,
    ) -> crate::Result<Vec<u8>> {
        #[derive(Serialize)]
        struct Input<'a> {
            #[serde(rename = "type")]
            kind: &'a str,
            payload: &'a Location,
        }
        #[derive(Serialize)]
        struct Payload<'a> {
            chain: &'a [u32],
            input: Input<'a>,
            output: &'a Location,
        }
        self.procedure(
            "SLIP10Derive",
            &Payload {
                chain,
                input: Input {
                    kind: source,
                    payload: source_location,
                },
                output,
            },
        )
        .await
    }

    pub async fn sign_ed25519(&self, private_key: &Location, msg: &str) -> crate::Result<Vec<u8>> {
        #[derive(Serialize)]
        struct Payload<'a> {
            #[serde(rename = "privateKey")]
            private_key: &'a Location,
            msg: &'a str,
        }
        self.procedure("Ed25519Sign", &Payload { private_key, msg })
            .await
    }

    async fn procedure<T: Serialize>(&self, kind: &str, payload: &T) -> crate::Result<Vec<u8>> {
        #[derive(Serialize)]
        struct Procedure<'a, T> {
            #[serde(rename = "type")]
            kind: &'a str,
            payload: &'a T,
        }
        #[derive(Serialize)]
        struct Args<'a, T> {
            #[serde(rename = "snapshotPath")]
            snapshot_path: &'a str,
            client: &'a str,
            vault: &'a str,
            procedure: Procedure<'a, T>,
        }
        crate::ipc::invoke(
            "plugin:stronghold|execute_procedure",
            &Args {
                snapshot_path: &self.path,
                client: &self.client,
                vault: &self.name,
                procedure: Procedure { kind, payload },
            },
        )
        .await
    }
}
