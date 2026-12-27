//! Place the current window at a well-known screen position.
//!
//! Discriminants match `tauri-plugin-positioner` `Position` (`TopLeft = 0` …
//! `Center = 8`). Tray-relative positions exist only when that plugin is built
//! with the `tray-icon` feature, so they are not in this enum.

use serde::Serialize;
use serde_json::Value;
use serde_repr::Serialize_repr;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr)]
#[repr(u16)]
pub enum Position {
    TopLeft = 0,
    TopRight = 1,
    BottomLeft = 2,
    BottomRight = 3,
    TopCenter = 4,
    BottomCenter = 5,
    LeftCenter = 6,
    RightCenter = 7,
    Center = 8,
}

pub async fn move_window(position: Position) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        position: Position,
    }
    crate::ipc::invoke_void("plugin:positioner|move_window", &Args { position }).await
}

pub async fn move_window_constrained(position: Position) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args {
        position: Position,
    }
    crate::ipc::invoke_void(
        "plugin:positioner|move_window_constrained",
        &Args { position },
    )
    .await
}

pub async fn set_tray_icon_state(position: &Value, size: &Value) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        position: &'a Value,
        size: &'a Value,
    }
    crate::ipc::invoke_void(
        "plugin:positioner|set_tray_icon_state",
        &Args { position, size },
    )
    .await
}
