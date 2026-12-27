//! Child webviews. Creating one requires Tauri's `unstable` feature on the host app.

use serde::Serialize;

use super::dpi::{Position, Size};
use super::event::{self, EventOptions, EventTarget, Unlisten};
use super::window::{self, BackgroundThrottlingPolicy, DragUnlisten, ScrollBarStyle, Window};
use crate::Color;
use crate::ipc;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebviewOptions {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transparent: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<bool>,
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
    /// `"allow"` or `"deny"` for `onNewWindow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_new_window: Option<NewWindowAction>,
}

#[derive(Clone, Debug, Serialize)]
pub struct NewWindowAction {
    pub action: String,
}

impl WebviewOptions {
    pub fn new(label: impl Into<String>, x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
            label: label.into(),
            url: None,
            transparent: None,
            focus: None,
            drag_drop_enabled: None,
            accept_first_mouse: None,
            user_agent: None,
            incognito: None,
            proxy_url: None,
            zoom_hotkeys_enabled: None,
            use_https_scheme: None,
            devtools: None,
            background_color: None,
            background_throttling: None,
            javascript_disabled: None,
            allow_link_preview: None,
            disable_input_accessory_view: None,
            data_directory: None,
            profile_identifier: None,
            scroll_bar_style: None,
            general_autofill_enabled: None,
            on_new_window: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Webview {
    pub label: String,
    pub window_label: String,
}

#[derive(Serialize)]
struct Label<'a> {
    label: &'a str,
}

impl Webview {
    pub fn from_label(label: impl Into<String>, window_label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            window_label: window_label.into(),
        }
    }

    pub fn get_current() -> crate::Result<Self> {
        Ok(Self::from_label(
            ipc::current_webview_label()?,
            ipc::current_webview_window_label()?,
        ))
    }

    pub fn window(&self) -> Window {
        Window::from_label(self.window_label.clone())
    }

    pub async fn create(window: &Window, mut options: WebviewOptions) -> crate::Result<Self> {
        let label = options.label.clone();
        if let Some(action) = options.on_new_window.take() {
            options.on_new_window = Some(action);
        }
        #[derive(Serialize)]
        struct Args<'a> {
            #[serde(rename = "windowLabel")]
            window_label: &'a str,
            options: &'a WebviewOptions,
        }
        ipc::invoke_void(
            "plugin:webview|create_webview",
            &Args {
                window_label: &window.label,
                options: &options,
            },
        )
        .await?;
        Ok(Self::from_label(label, window.label.clone()))
    }

    pub async fn listen<T, F>(&self, event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten>
    where
        T: serde::de::DeserializeOwned + 'static,
        F: FnMut(event::Event<T>) + 'static,
    {
        event::listen_with(
            event,
            handler,
            EventOptions {
                target: EventTarget::webview(self.label.clone()),
            },
        )
        .await
    }

    pub async fn close(&self) -> crate::Result<()> {
        ipc::invoke_void(
            "plugin:webview|webview_close",
            &Label { label: &self.label },
        )
        .await
    }

    pub async fn set_size(&self, value: impl Into<Size>) -> crate::Result<()> {
        let value = value.into();
        self.set("plugin:webview|set_webview_size", &value).await
    }

    pub async fn set_position(&self, value: impl Into<Position>) -> crate::Result<()> {
        let value = value.into();
        self.set("plugin:webview|set_webview_position", &value)
            .await
    }

    pub async fn set_focus(&self) -> crate::Result<()> {
        ipc::invoke_void(
            "plugin:webview|set_webview_focus",
            &Label { label: &self.label },
        )
        .await
    }

    pub async fn set_auto_resize(&self, value: bool) -> crate::Result<()> {
        self.set("plugin:webview|set_webview_auto_resize", &value)
            .await
    }

    pub async fn hide(&self) -> crate::Result<()> {
        ipc::invoke_void("plugin:webview|webview_hide", &Label { label: &self.label }).await
    }

    pub async fn show(&self) -> crate::Result<()> {
        ipc::invoke_void("plugin:webview|webview_show", &Label { label: &self.label }).await
    }

    pub async fn set_zoom(&self, value: f64) -> crate::Result<()> {
        self.set("plugin:webview|set_webview_zoom", &value).await
    }

    pub async fn reparent(&self, window: impl AsRef<str>) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a> {
            label: &'a str,
            window: &'a str,
        }
        ipc::invoke_void(
            "plugin:webview|reparent",
            &Args {
                label: &self.label,
                window: window.as_ref(),
            },
        )
        .await
    }

    pub async fn clear_all_browsing_data() -> crate::Result<()> {
        ipc::invoke_unit("plugin:webview|clear_all_browsing_data").await
    }

    pub async fn set_background_color(&self, value: Option<&Color>) -> crate::Result<()> {
        self.set("plugin:webview|set_webview_background_color", &value)
            .await
    }

    pub async fn on_drag_drop<F>(&self, handler: F) -> crate::Result<DragUnlisten>
    where
        F: FnMut(window::DragDrop) + 'static,
    {
        self.window().on_drag_drop(handler).await
    }

    async fn set<T: Serialize>(&self, cmd: &str, value: &T) -> crate::Result<()> {
        #[derive(Serialize)]
        struct Args<'a, T> {
            label: &'a str,
            value: &'a T,
        }
        ipc::invoke_void(
            cmd,
            &Args {
                label: &self.label,
                value,
            },
        )
        .await
    }
}

pub fn current_webview() -> crate::Result<Webview> {
    Webview::get_current()
}
