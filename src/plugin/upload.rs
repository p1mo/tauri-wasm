//! Upload a file as an HTTP body, or download a URL to disk.

use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

use crate::ipc::Channel;

#[derive(Clone, Copy, Debug)]
pub enum HttpMethod {
    Post,
    Put,
    Patch,
}

impl HttpMethod {
    fn as_str(self) -> &'static str {
        match self {
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
        }
    }
}

fn headers_map(headers: &[(String, String)]) -> BTreeMap<&str, &str> {
    headers
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect()
}

pub async fn upload<F>(
    url: &str,
    file_path: &str,
    headers: &[(String, String)],
    method: HttpMethod,
    on_progress: F,
) -> crate::Result<String>
where
    F: FnMut(Value) + 'static,
{
    let progress = Channel::new(on_progress)?;
    let headers = headers_map(headers);
    #[derive(Serialize)]
    struct Args<'a> {
        url: &'a str,
        #[serde(rename = "filePath")]
        file_path: &'a str,
        headers: BTreeMap<&'a str, &'a str>,
        method: &'a str,
        #[serde(rename = "onProgress")]
        on_progress: &'a str,
    }
    crate::ipc::invoke(
        "plugin:upload|upload",
        &Args {
            url,
            file_path,
            headers,
            method: method.as_str(),
            on_progress: progress.token(),
        },
    )
    .await
}

pub async fn download<F>(
    url: &str,
    file_path: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    on_progress: F,
) -> crate::Result<()>
where
    F: FnMut(Value) + 'static,
{
    let progress = Channel::new(on_progress)?;
    let headers = headers_map(headers);
    #[derive(Serialize)]
    struct Args<'a> {
        url: &'a str,
        #[serde(rename = "filePath")]
        file_path: &'a str,
        headers: BTreeMap<&'a str, &'a str>,
        #[serde(rename = "onProgress")]
        on_progress: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        body: Option<&'a str>,
    }
    crate::ipc::invoke_void(
        "plugin:upload|download",
        &Args {
            url,
            file_path,
            headers,
            on_progress: progress.token(),
            body,
        },
    )
    .await
}
