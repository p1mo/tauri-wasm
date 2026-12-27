//! HTTP requests made by the Rust backend, so they are not subject to CORS.
//!
//! The body is sent as raw bytes. The response body is read to completion.

use std::cell::Cell;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ipc::{self, InvokeOptions};

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyConfig {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basic_auth: Option<BasicAuth>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_proxy: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct BasicAuth {
    pub username: String,
    pub password: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Proxy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<Value>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Danger {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_invalid_certs: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_invalid_hostnames: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct Request<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a [(String, String)],
    pub body: &'a [u8],
    pub max_redirections: Option<u32>,
    pub connect_timeout: Option<u64>,
    pub proxy: Option<&'a Proxy>,
    pub danger: Option<&'a Danger>,
}

impl<'a> Request<'a> {
    pub fn get(url: &'a str) -> Self {
        Self {
            method: "GET",
            url,
            headers: &[],
            body: &[],
            max_redirections: None,
            connect_timeout: None,
            proxy: None,
            danger: None,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FetchSend {
    status: u16,
    status_text: String,
    headers: Vec<(String, String)>,
    url: String,
    rid: f64,
}

pub struct Response {
    pub status: u16,
    pub status_text: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    rid: u32,
    finished: Cell<bool>,
}

impl Response {
    pub fn rid(&self) -> u32 {
        self.rid
    }

    pub async fn bytes(&self) -> crate::Result<Vec<u8>> {
        let mut body = Vec::new();
        loop {
            #[derive(Serialize)]
            struct Args {
                rid: u32,
            }
            let chunk = load_bytes("plugin:http|fetch_read_body", &Args { rid: self.rid }).await?;
            if chunk.is_empty() {
                break;
            }
            let done = *chunk.last().unwrap() == 1;
            body.extend_from_slice(&chunk[..chunk.len() - 1]);
            if done {
                break;
            }
        }
        self.finished.set(true);
        Ok(body)
    }

    pub async fn text(&self) -> crate::Result<String> {
        let bytes = self.bytes().await?;
        String::from_utf8(bytes).map_err(|err| crate::Error::Command(err.to_string()))
    }

    pub async fn json<T: serde::de::DeserializeOwned>(&self) -> crate::Result<T> {
        let text = self.text().await?;
        serde_json::from_str(&text).map_err(|err| crate::Error::Serde(err.to_string()))
    }

    pub async fn cancel(self) -> crate::Result<()> {
        self.finished.set(true);
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        ipc::invoke_void("plugin:http|fetch_cancel_body", &Args { rid: self.rid }).await
    }
}

impl Drop for Response {
    fn drop(&mut self) {
        if self.finished.get() {
            return;
        }
        let rid = self.rid;
        wasm_bindgen_futures::spawn_local(async move {
            #[derive(Serialize)]
            struct Args {
                rid: u32,
            }
            let _ = ipc::invoke_void("plugin:http|fetch_cancel_body", &Args { rid }).await;
        });
    }
}

pub async fn fetch(request: &Request<'_>) -> crate::Result<Response> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct ClientConfig<'a> {
        method: &'a str,
        url: &'a str,
        headers: &'a [(String, String)],
        #[serde(skip_serializing_if = "Option::is_none")]
        max_redirections: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        connect_timeout: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        proxy: Option<&'a Proxy>,
        #[serde(skip_serializing_if = "Option::is_none")]
        danger: Option<&'a Danger>,
    }
    let config = ClientConfig {
        method: request.method,
        url: request.url,
        headers: request.headers,
        max_redirections: request.max_redirections,
        connect_timeout: request.connect_timeout,
        proxy: request.proxy,
        danger: request.danger,
    };
    let json =
        serde_json::to_string(&config).map_err(|err| crate::Error::Serde(err.to_string()))?;
    let encoded = js_sys::encode_uri_component(&json)
        .as_string()
        .unwrap_or(json);
    let options = InvokeOptions {
        headers: vec![("client-config".into(), encoded)],
    };
    let request_rid_value =
        ipc::invoke_raw("plugin:http|fetch", request.body, Some(&options)).await?;
    let request_rid = request_rid_value.as_f64().ok_or_else(|| {
        crate::Error::Command("plugin:http|fetch did not return a resource id".into())
    })? as u32;
    #[derive(Serialize)]
    struct Send {
        rid: u32,
    }
    let sent: Result<FetchSend, crate::Error> =
        ipc::invoke("plugin:http|fetch_send", &Send { rid: request_rid }).await;
    let sent = match sent {
        Ok(sent) => sent,
        Err(err) => {
            let _ = ipc::invoke_void("plugin:http|fetch_cancel", &Send { rid: request_rid }).await;
            return Err(err);
        }
    };
    Ok(Response {
        status: sent.status,
        status_text: sent.status_text,
        url: sent.url,
        headers: sent.headers,
        rid: sent.rid as u32,
        finished: Cell::new(false),
    })
}

async fn load_bytes<A: Serialize>(cmd: &str, args: &A) -> crate::Result<Vec<u8>> {
    let value = ipc::invoke_js(cmd, args).await?;
    ipc::js_bytes(&value)
}
