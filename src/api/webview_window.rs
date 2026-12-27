//! A window that hosts one webview. This is the type most apps create.

use std::ops::Deref;

use serde::Serialize;

use super::webview::NewWindowAction;
use super::window::{BackgroundThrottlingPolicy, ScrollBarStyle, Window, WindowOptions};
use crate::Color;
use crate::ipc;

/// Extra webview fields merged into `plugin:webview|create_webview_window`.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebviewWindowConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag_drop_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_first_mouse: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incognito: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoom_hotkeys_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_https_scheme: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devtools: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_throttling: Option<BackgroundThrottlingPolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub javascript_disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_link_preview: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_input_accessory_view: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_identifier: Option<[u8; 16]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scroll_bar_style: Option<ScrollBarStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub general_autofill_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_new_window: Option<NewWindowAction>,
}

#[derive(Clone)]
pub struct WebviewWindow {
    window: Window,
}

impl Deref for WebviewWindow {
    type Target = Window;

    fn deref(&self) -> &Window {
        &self.window
    }
}

impl WebviewWindow {
    pub fn from_label(label: impl Into<String>) -> Self {
        Self {
            window: Window::from_label(label),
        }
    }

    pub fn get_current() -> crate::Result<Self> {
        Ok(Self::from_label(ipc::current_window_label()?))
    }

    pub async fn get_all() -> crate::Result<Vec<Self>> {
        Ok(Window::get_all()
            .await?
            .into_iter()
            .map(|window| Self { window })
            .collect())
    }

    pub async fn get_by_label(label: impl AsRef<str>) -> crate::Result<Option<Self>> {
        Ok(Window::get_by_label(label)
            .await?
            .map(|window| Self { window }))
    }

    pub async fn create(
        label: impl Into<String>,
        window: WindowOptions,
        webview: WebviewWindowConfig,
    ) -> crate::Result<Self> {
        let handle = Self::from_label(label);
        #[derive(Serialize)]
        struct Payload {
            #[serde(flatten)]
            window: WindowOptions,
            #[serde(flatten)]
            webview: WebviewWindowConfig,
        }
        let mut window = window;
        window.label = handle.label.clone();
        #[derive(Serialize)]
        struct Args {
            options: Payload,
        }
        ipc::invoke_void(
            "plugin:webview|create_webview_window",
            &Args {
                options: Payload { window, webview },
            },
        )
        .await?;
        Ok(handle)
    }

    pub fn webview(&self) -> super::webview::Webview {
        super::webview::Webview::from_label(self.label.clone(), self.label.clone())
    }
}

pub fn current_webview_window() -> crate::Result<WebviewWindow> {
    WebviewWindow::get_current()
}
