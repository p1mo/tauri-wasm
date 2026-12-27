//! Application metadata and lifecycle.
//!
//! Targets the Tauri 2.13 `plugin:app` commands.

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::Theme;
use crate::ipc::{self, PluginListener};

/// 16-byte browsing-data profile identifier (macOS, iOS, Windows).
pub type ProfileIdentifier = [u8; 16];

/// Application bundle type. `Pacman` was added in Tauri 2.7.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BundleType {
    Nsis,
    Msi,
    Deb,
    Rpm,
    Appimage,
    Pacman,
    App,
}

pub async fn get_version() -> crate::Result<Version> {
    let raw: String = ipc::invoke_args("plugin:app|version").await?;
    raw.parse()
        .map_err(|err: semver::Error| crate::Error::Serde(err.to_string()))
}

pub async fn get_name() -> crate::Result<String> {
    ipc::invoke_args("plugin:app|name").await
}

pub async fn get_tauri_version() -> crate::Result<Version> {
    let raw: String = ipc::invoke_args("plugin:app|tauri_version").await?;
    raw.parse()
        .map_err(|err: semver::Error| crate::Error::Serde(err.to_string()))
}

pub async fn get_identifier() -> crate::Result<String> {
    ipc::invoke_args("plugin:app|identifier").await
}

pub async fn show() -> crate::Result<()> {
    ipc::invoke_unit("plugin:app|app_show").await
}

pub async fn hide() -> crate::Result<()> {
    ipc::invoke_unit("plugin:app|app_hide").await
}

pub async fn fetch_data_store_identifiers() -> crate::Result<Vec<ProfileIdentifier>> {
    ipc::invoke_args("plugin:app|fetch_data_store_identifiers").await
}

pub async fn remove_data_store(uuid: ProfileIdentifier) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        uuid: ProfileIdentifier,
    }
    ipc::invoke_void("plugin:app|remove_data_store", &Args { uuid }).await
}

/// Browsing-data profiles. Replaces [`fetch_data_store_identifiers`] on Tauri 2.13 and adds Windows.
pub async fn fetch_profile_identifiers() -> crate::Result<Vec<ProfileIdentifier>> {
    ipc::invoke_args("plugin:app|fetch_profile_identifiers").await
}

pub async fn remove_profile(profile_identifier: ProfileIdentifier) -> crate::Result<()> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Args {
        profile_identifier: ProfileIdentifier,
    }
    ipc::invoke_void("plugin:app|remove_profile", &Args { profile_identifier }).await
}

pub async fn default_window_icon() -> crate::Result<Option<crate::api::image::Image>> {
    let rid: Option<f64> = ipc::invoke_args("plugin:app|default_window_icon").await?;
    Ok(rid.map(|rid| crate::api::image::Image::from_rid(rid as u32)))
}

/// `None` follows the system theme.
pub async fn set_theme(theme: Option<Theme>) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        theme: Option<Theme>,
    }
    ipc::invoke_void("plugin:app|set_app_theme", &Args { theme }).await
}

pub async fn set_dock_visibility(visible: bool) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        visible: bool,
    }
    ipc::invoke_void("plugin:app|set_dock_visibility", &Args { visible }).await
}

pub async fn get_bundle_type() -> crate::Result<BundleType> {
    ipc::invoke_args("plugin:app|bundle_type").await
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnBackButtonPressPayload {
    pub can_go_back: bool,
}

pub async fn on_back_button_press<F>(
    handler: F,
) -> crate::Result<PluginListener<OnBackButtonPressPayload>>
where
    F: FnMut(OnBackButtonPressPayload) + 'static,
{
    ipc::add_plugin_listener("app", "back-button", handler).await
}

pub async fn supports_multiple_windows() -> crate::Result<bool> {
    ipc::invoke_args("plugin:app|supports_multiple_windows").await
}

/// Exit the app. On Android the activity is finished and `code` is ignored.
pub async fn exit(code: i32) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        code: i32,
    }
    ipc::invoke_void("plugin:app|exit", &Args { code }).await
}
