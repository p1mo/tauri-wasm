//! Types shared by more than one Tauri module.
//!
//! Discriminant values match Tauri 2.13 (`tauri::path::BaseDirectory`).

use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

/// Root directory for a path or filesystem command.
///
/// The numeric values are the ones the Tauri IPC layer expects. They changed
/// after the early 2.0 betas; this matches Tauri 2.13.
#[derive(Serialize_repr, Deserialize_repr, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
#[non_exhaustive]
pub enum BaseDirectory {
    Audio = 1,
    Cache = 2,
    Config = 3,
    Data = 4,
    LocalData = 5,
    Document = 6,
    Download = 7,
    Picture = 8,
    Public = 9,
    Video = 10,
    Resource = 11,
    Temp = 12,
    AppConfig = 13,
    AppData = 14,
    AppLocalData = 15,
    AppCache = 16,
    AppLog = 17,
    Desktop = 18,
    Executable = 19,
    Font = 20,
    Home = 21,
    Runtime = 22,
    Template = 23,
}

/// Light or dark appearance of a window or of the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
}

/// macOS title bar style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TitleBarStyle {
    Visible,
    Transparent,
    Overlay,
}

/// Color accepted by window and webview commands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Color {
    Rgba {
        red: u8,
        green: u8,
        blue: u8,
        alpha: u8,
    },
    Rgb([u8; 3]),
    RgbaArray([u8; 4]),
    Css(String),
}

impl Color {
    pub fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self::Rgba {
            red,
            green,
            blue,
            alpha,
        }
    }

    pub fn css(value: impl Into<String>) -> Self {
        Self::Css(value.into())
    }
}
