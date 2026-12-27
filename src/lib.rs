//! Pure Rust bindings for the Tauri 2.13 webview API.
//!
//! Commands are sent through `globalThis.__TAURI_INTERNALS__`. This crate does
//! not ship JavaScript or TypeScript, and it does not need `withGlobalTauri`.
//!
//! ```rust,no_run
//! use tauri_wasm_rs::api::app::get_name;
//! use wasm_bindgen_futures::spawn_local;
//!
//! fn start() {
//!     spawn_local(async move {
//!         let name = get_name().await.unwrap();
//!         tauri_wasm_rs::js::console::log(&name);
//!     });
//! }
//! ```

pub mod ipc;
mod types;

pub use ipc::{
    Channel, InvokeOptions, PluginListener, Resource, check_permissions, convert_file_src,
    is_tauri, request_permissions,
};
pub use types::{BaseDirectory, Color, Theme, TitleBarStyle};

pub mod api {
    #[cfg(feature = "app")]
    pub mod app;
    #[cfg(feature = "core")]
    pub mod core;
    #[cfg(feature = "dpi")]
    pub mod dpi;
    #[cfg(feature = "event")]
    pub mod event;
    #[cfg(feature = "image")]
    pub mod image;
    #[cfg(feature = "menu")]
    pub mod menu;
    #[cfg(feature = "mocks")]
    pub mod mocks;
    #[cfg(feature = "path")]
    pub mod path;
    #[cfg(feature = "tray")]
    pub mod tray;
    #[cfg(feature = "webview")]
    pub mod webview;
    #[cfg(feature = "webview-window")]
    pub mod webview_window;
    #[cfg(feature = "window")]
    pub mod window;
}

pub mod plugin {
    #[cfg(feature = "autostart")]
    pub mod autostart;
    #[cfg(feature = "barcode-scanner")]
    pub mod barcode_scanner;
    #[cfg(feature = "biometric")]
    pub mod biometric;
    #[cfg(feature = "cli")]
    pub mod cli;
    #[cfg(feature = "clipboard-manager")]
    pub mod clipboard_manager;
    #[cfg(feature = "deep-link")]
    pub mod deep_link;
    #[cfg(feature = "dialog")]
    pub mod dialog;
    #[cfg(feature = "fs")]
    pub mod fs;
    #[cfg(feature = "geolocation")]
    pub mod geolocation;
    #[cfg(feature = "global-shortcut")]
    pub mod global_shortcut;
    #[cfg(feature = "haptics")]
    pub mod haptics;
    #[cfg(feature = "http")]
    pub mod http;
    #[cfg(feature = "log")]
    pub mod log;
    #[cfg(feature = "nfc")]
    pub mod nfc;
    #[cfg(feature = "notification")]
    pub mod notification;
    #[cfg(feature = "opener")]
    pub mod opener;
    #[cfg(feature = "os")]
    pub mod os;
    #[cfg(feature = "positioner")]
    pub mod positioner;
    #[cfg(feature = "process")]
    pub mod process;
    #[cfg(feature = "shell")]
    pub mod shell;
    #[cfg(feature = "sql")]
    pub mod sql;
    #[cfg(feature = "store")]
    pub mod store;
    #[cfg(feature = "stronghold")]
    pub mod stronghold;
    #[cfg(feature = "updater")]
    pub mod updater;
    #[cfg(feature = "upload")]
    pub mod upload;
    #[cfg(feature = "websocket")]
    pub mod websocket;
    #[cfg(feature = "window-state")]
    pub mod window_state;
}

/// Browser console helpers. These bind the webview `console` object, not Tauri.
pub mod js;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Clone, Eq, PartialEq, Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Command(String),
    #[error("failed to parse IPC payload: {0}")]
    Serde(String),
    /// `__TAURI_INTERNALS__` is missing. The page is not running inside Tauri.
    #[error("not running inside a Tauri webview")]
    NotTauri,
}

impl From<serde_wasm_bindgen::Error> for Error {
    fn from(value: serde_wasm_bindgen::Error) -> Self {
        Self::Serde(value.to_string())
    }
}

impl From<wasm_bindgen::JsValue> for Error {
    fn from(value: wasm_bindgen::JsValue) -> Self {
        if let Some(text) = value.as_string() {
            Self::Command(text)
        } else {
            Self::Command(format!("{value:?}"))
        }
    }
}

/// Contract test. A fake `__TAURI_INTERNALS__` checks command names and payload
/// shapes. The real end-to-end run is the Tauri app in `e2e/`, started with
/// `scripts/e2e.sh`.
///
/// Run the contract test with `wasm-pack test --node --features e2e`.
#[cfg(all(test, target_arch = "wasm32", feature = "e2e"))]
mod e2e;
