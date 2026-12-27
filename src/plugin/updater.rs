//! Check, download, and install updates.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ipc::{self, Channel, Resource};

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<(String, String)>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_proxy: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DownloadOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<(String, String)>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart_after_install: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateMetadata {
    rid: f64,
    current_version: String,
    version: String,
    date: Option<String>,
    body: Option<String>,
    raw_json: Value,
}

pub struct Update {
    resource: Resource,
    pub current_version: String,
    pub version: String,
    pub date: Option<String>,
    pub body: Option<String>,
    pub raw_json: Value,
    downloaded: Option<Resource>,
}

impl Update {
    pub fn rid(&self) -> u32 {
        self.resource.rid()
    }

    pub async fn download<F>(
        &mut self,
        options: Option<&DownloadOptions>,
        on_event: F,
    ) -> crate::Result<()>
    where
        F: FnMut(Value) + 'static,
    {
        let channel = Channel::new(on_event)?;
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "onEvent")]
            on_event: &'a str,
            rid: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            headers: Option<&'a Vec<(String, String)>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            timeout: Option<u64>,
        }
        let downloaded: f64 = ipc::invoke(
            "plugin:updater|download",
            &Args {
                on_event: channel.token(),
                rid: self.rid(),
                headers: options.and_then(|options| options.headers.as_ref()),
                timeout: options.and_then(|options| options.timeout),
            },
        )
        .await?;
        if let Some(previous) = self.downloaded.take() {
            let _ = previous.close().await;
        }
        self.downloaded = Some(Resource::from_rid(downloaded as u32));
        Ok(())
    }

    pub async fn install(&mut self, options: Option<&InstallOptions>) -> crate::Result<()> {
        let bytes = self.downloaded.take().ok_or_else(|| {
            crate::Error::Command("Update::install called before Update::download".into())
        })?;
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "updateRid")]
            update_rid: u32,
            #[serde(rename = "bytesRid")]
            bytes_rid: u32,
            #[serde(flatten)]
            options: Option<&'a InstallOptions>,
        }
        ipc::invoke_void(
            "plugin:updater|install",
            &Args {
                update_rid: self.rid(),
                bytes_rid: bytes.rid(),
                options,
            },
        )
        .await
    }

    pub async fn download_and_install<F>(
        &self,
        download: Option<&DownloadOptions>,
        install: Option<&InstallOptions>,
        on_event: F,
    ) -> crate::Result<()>
    where
        F: FnMut(Value) + 'static,
    {
        let channel = Channel::new(on_event)?;
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Args<'a> {
            #[serde(rename = "onEvent")]
            on_event: &'a str,
            rid: u32,
            #[serde(skip_serializing_if = "Option::is_none")]
            headers: Option<&'a Vec<(String, String)>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            timeout: Option<u64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            restart_after_install: Option<bool>,
        }
        ipc::invoke_void(
            "plugin:updater|download_and_install",
            &Args {
                on_event: channel.token(),
                rid: self.rid(),
                headers: download.and_then(|options| options.headers.as_ref()),
                timeout: download.and_then(|options| options.timeout),
                restart_after_install: install.and_then(|options| options.restart_after_install),
            },
        )
        .await
    }

    pub async fn close(self) -> crate::Result<()> {
        if let Some(bytes) = self.downloaded {
            let _ = bytes.close().await;
        }
        self.resource.close().await
    }
}

pub async fn check(options: Option<&CheckOptions>) -> crate::Result<Option<Update>> {
    let metadata: Option<UpdateMetadata> = match options {
        Some(options) => ipc::invoke("plugin:updater|check", options).await?,
        None => ipc::invoke_args("plugin:updater|check").await?,
    };
    Ok(metadata.map(|metadata| Update {
        resource: Resource::from_rid(metadata.rid as u32),
        current_version: metadata.current_version,
        version: metadata.version,
        date: metadata.date,
        body: metadata.body,
        raw_json: metadata.raw_json,
        downloaded: None,
    }))
}
