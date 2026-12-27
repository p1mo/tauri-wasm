//! Device position. Desktop builds resolve without a real GPS reading.

use serde::{Deserialize, Serialize};

use crate::ipc::{self, Channel, PermissionState};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionOptions {
    pub enable_high_accuracy: bool,
    pub timeout: u64,
    pub maximum_age: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy: f64,
    pub altitude_accuracy: Option<f64>,
    pub altitude: Option<f64>,
    pub speed: Option<f64>,
    pub heading: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Position {
    pub timestamp: f64,
    pub coords: Coordinates,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionStatus {
    pub location: PermissionState,
    pub coarse_location: PermissionState,
}

/// A position watch. Dropping it does not stop the native watcher; call [`Watcher::clear`].
pub struct Watcher {
    id: u32,
    _channel: Channel<serde_json::Value>,
}

impl Watcher {
    pub fn id(&self) -> u32 {
        self.id
    }

    pub async fn clear(self) -> crate::Result<()> {
        clear_watch(self.id).await
    }
}

pub async fn get_current_position(options: Option<&PositionOptions>) -> crate::Result<Position> {
    #[derive(Serialize)]
    struct Args<'a> {
        #[serde(skip_serializing_if = "Option::is_none")]
        options: Option<&'a PositionOptions>,
    }
    ipc::invoke("plugin:geolocation|get_current_position", &Args { options }).await
}

/// `on_position` receives a fix. `on_error` receives the error string the plugin sends on the same channel.
pub async fn watch_position<F, E>(
    options: &PositionOptions,
    mut on_position: F,
    mut on_error: E,
) -> crate::Result<Watcher>
where
    F: FnMut(Position) + 'static,
    E: FnMut(String) + 'static,
{
    let channel = Channel::<serde_json::Value>::new(move |message| {
        if let Some(text) = message.as_str() {
            on_error(text.to_string());
        } else if let Ok(position) = serde_json::from_value::<Position>(message) {
            on_position(position);
        }
    })?;
    let id = channel
        .token()
        .strip_prefix("__CHANNEL__:")
        .and_then(|id| id.parse().ok())
        .unwrap_or(0);
    #[derive(Serialize)]
    struct Args<'a> {
        options: &'a PositionOptions,
        channel: &'a str,
    }
    ipc::invoke_void(
        "plugin:geolocation|watch_position",
        &Args {
            options,
            channel: channel.token(),
        },
    )
    .await?;
    Ok(Watcher {
        id,
        _channel: channel,
    })
}

pub async fn clear_watch(channel_id: u32) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        #[serde(rename = "channelId")]
        channel_id: u32,
    }
    ipc::invoke_void("plugin:geolocation|clear_watch", &Args { channel_id }).await
}

pub async fn check_permissions() -> crate::Result<PermissionStatus> {
    ipc::check_permissions("geolocation").await
}

pub async fn request_permissions(permissions: Option<&[&str]>) -> crate::Result<PermissionStatus> {
    #[derive(Serialize)]
    struct Args<'a> {
        permissions: Option<&'a [&'a str]>,
    }
    ipc::invoke(
        "plugin:geolocation|request_permissions",
        &Args { permissions },
    )
    .await
}
