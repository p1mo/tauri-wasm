//! Native open, save, and message dialogs.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, Serialize)]
pub struct DialogFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenDialogOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<DialogFilter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiple: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directory: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recursive: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_create_directories: Option<bool>,
    /// `document`, `media`, `image`, or `video`. Mobile only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picker_mode: Option<String>,
    /// `copy` or `scoped`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_access_mode: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDialogOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<DialogFilter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_create_directories: Option<bool>,
}

/// One path, or several when `multiple` is set. `None` means the user cancelled.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum FilePath {
    One(String),
    Many(Vec<String>),
}

/// Buttons accepted by [`message`]. Preset names or the custom shapes the Rust side expects.
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum MessageButtons {
    Preset(String),
    Custom(Value),
}

impl MessageButtons {
    pub fn ok() -> Self {
        Self::Preset("Ok".into())
    }
    pub fn ok_cancel() -> Self {
        Self::Preset("OkCancel".into())
    }
    pub fn yes_no() -> Self {
        Self::Preset("YesNo".into())
    }
    pub fn yes_no_cancel() -> Self {
        Self::Preset("YesNoCancel".into())
    }
    pub fn ok_custom(ok: impl Into<String>) -> Self {
        Self::Custom(json!({ "OkCustom": ok.into() }))
    }
    pub fn ok_cancel_custom(ok: impl Into<String>, cancel: impl Into<String>) -> Self {
        Self::Custom(json!({ "OkCancelCustom": [ok.into(), cancel.into()] }))
    }
    pub fn yes_no_cancel_custom(
        yes: impl Into<String>,
        no: impl Into<String>,
        cancel: impl Into<String>,
    ) -> Self {
        Self::Custom(json!({ "YesNoCancelCustom": [yes.into(), no.into(), cancel.into()] }))
    }
}

#[derive(Clone, Debug, Default)]
pub struct MessageOptions {
    pub title: Option<String>,
    /// `info`, `warning`, or `error`.
    pub kind: Option<String>,
    pub buttons: Option<MessageButtons>,
}

pub async fn open(options: &OpenDialogOptions) -> crate::Result<Option<FilePath>> {
    #[derive(Serialize)]
    struct Args<'a> {
        options: &'a OpenDialogOptions,
    }
    crate::ipc::invoke("plugin:dialog|open", &Args { options }).await
}

pub async fn save(options: &SaveDialogOptions) -> crate::Result<Option<String>> {
    #[derive(Serialize)]
    struct Args<'a> {
        options: &'a SaveDialogOptions,
    }
    crate::ipc::invoke("plugin:dialog|save", &Args { options }).await
}

/// Shows a message dialog. The result is `Yes`, `No`, `Ok`, `Cancel`, or a custom label.
pub async fn message(text: &str, options: &MessageOptions) -> crate::Result<String> {
    #[derive(Serialize)]
    struct Args<'a> {
        message: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        title: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        kind: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        buttons: Option<&'a MessageButtons>,
    }
    crate::ipc::invoke(
        "plugin:dialog|message",
        &Args {
            message: text,
            title: options.title.as_deref(),
            kind: options.kind.as_deref(),
            buttons: options.buttons.as_ref(),
        },
    )
    .await
}

/// Yes/No dialog. `ok_label` defaults to `Yes` and `cancel_label` to `No`.
pub async fn ask(
    text: &str,
    title: Option<&str>,
    kind: Option<&str>,
    ok_label: Option<&str>,
    cancel_label: Option<&str>,
) -> crate::Result<bool> {
    let custom = ok_label.is_some() || cancel_label.is_some();
    let ok = ok_label.unwrap_or("Yes");
    let buttons = if custom {
        MessageButtons::ok_cancel_custom(ok, cancel_label.unwrap_or("No"))
    } else {
        MessageButtons::yes_no()
    };
    let result = message(
        text,
        &MessageOptions {
            title: title.map(str::to_string),
            kind: kind.map(str::to_string),
            buttons: Some(buttons),
        },
    )
    .await?;
    Ok(result == ok)
}

/// Ok/Cancel dialog. `ok_label` defaults to `Ok` and `cancel_label` to `Cancel`.
pub async fn confirm(
    text: &str,
    title: Option<&str>,
    kind: Option<&str>,
    ok_label: Option<&str>,
    cancel_label: Option<&str>,
) -> crate::Result<bool> {
    let custom = ok_label.is_some() || cancel_label.is_some();
    let ok = ok_label.unwrap_or("Ok");
    let buttons = if custom {
        MessageButtons::ok_cancel_custom(ok, cancel_label.unwrap_or("Cancel"))
    } else {
        MessageButtons::ok_cancel()
    };
    let result = message(
        text,
        &MessageOptions {
            title: title.map(str::to_string),
            kind: kind.map(str::to_string),
            buttons: Some(buttons),
        },
    )
    .await?;
    Ok(result == ok)
}
