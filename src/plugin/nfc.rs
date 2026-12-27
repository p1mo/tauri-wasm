//! NFC tag scan and write. Mobile only; desktop rejects the commands.

use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

pub const RTD_TEXT: [u8; 1] = [0x54];
pub const RTD_URI: [u8; 1] = [0x55];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum TypeNameFormat {
    Empty = 0,
    NfcWellKnown = 1,
    Media = 2,
    AbsoluteUri = 3,
    NfcExternal = 4,
    Unknown = 5,
    Unchanged = 6,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub format: TypeNameFormat,
    pub kind: Vec<u8>,
    pub id: Vec<u8>,
    pub payload: Vec<u8>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UriFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_prefix: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<UriFilter>,
    /// Android tech lists. Each inner list is a conjunction; lists are alternatives.
    #[serde(rename = "techLists", skip_serializing_if = "Option::is_none")]
    pub tech_lists: Option<Vec<Vec<String>>>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ScanKind {
    Tag(TagFilter),
    Ndef(TagFilter),
}

#[derive(Clone, Debug, Default)]
pub struct ScanOptions {
    pub keep_session_alive: bool,
    pub message: Option<String>,
    pub success_message: Option<String>,
}

pub async fn scan(kind: &ScanKind, options: &ScanOptions) -> crate::Result<serde_json::Value> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Args<'a> {
        kind: &'a ScanKind,
        keep_session_alive: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        message: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        success_message: Option<&'a str>,
    }
    crate::ipc::invoke(
        "plugin:nfc|scan",
        &Args {
            kind,
            keep_session_alive: options.keep_session_alive,
            message: options.message.as_deref(),
            success_message: options.success_message.as_deref(),
        },
    )
    .await
}

pub async fn write(records: &[Record], kind: Option<&ScanKind>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        records: &'a [Record],
        #[serde(skip_serializing_if = "Option::is_none")]
        kind: Option<&'a ScanKind>,
    }
    crate::ipc::invoke_void("plugin:nfc|write", &Args { records, kind }).await
}

pub async fn is_available() -> crate::Result<bool> {
    #[derive(Deserialize)]
    struct Response {
        available: bool,
    }
    let response: Response = crate::ipc::invoke_args("plugin:nfc|is_available").await?;
    Ok(response.available)
}
