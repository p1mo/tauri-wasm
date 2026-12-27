//! Upload a file as an HTTP body, or download a URL to disk.

use serde::Serialize;
use serde_json::Value;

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

fn transfer_id() -> u32 {
    (js_sys::Math::random() * (u32::MAX as f64)) as u32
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
    #[derive(Serialize)]
    struct Args<'a> {
        id: u32,
        url: &'a str,
        #[serde(rename = "filePath")]
        file_path: &'a str,
        headers: Vec<(String, String)>,
        method: &'a str,
        #[serde(rename = "onProgress")]
        on_progress: &'a str,
    }
    crate::ipc::invoke(
        "plugin:upload|upload",
        &Args {
            id: transfer_id(),
            url,
            file_path,
            headers: headers.to_vec(),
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
    #[derive(Serialize)]
    struct Args<'a> {
        id: u32,
        url: &'a str,
        #[serde(rename = "filePath")]
        file_path: &'a str,
        headers: Vec<(String, String)>,
        #[serde(rename = "onProgress")]
        on_progress: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        body: Option<&'a str>,
    }
    crate::ipc::invoke_void(
        "plugin:upload|download",
        &Args {
            id: transfer_id(),
            url,
            file_path,
            headers: headers.to_vec(),
            on_progress: progress.token(),
            body,
        },
    )
    .await
}
