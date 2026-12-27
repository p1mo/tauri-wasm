//! Forward log records to the Tauri log plugin.
//!
//! Levels are the numeric values the Rust plugin deserializes (`Trace = 1` … `Error = 5`).

use serde::Serialize;
use serde_repr::Serialize_repr;
use std::collections::BTreeMap;

use crate::api::event::{Event, Unlisten};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr)]
#[repr(u16)]
pub enum LogLevel {
    Trace = 1,
    Debug = 2,
    Info = 3,
    Warn = 4,
    Error = 5,
}

#[derive(Clone, Debug, Default)]
pub struct LogOptions {
    pub file: Option<String>,
    pub line: Option<u32>,
    pub key_values: Option<BTreeMap<String, String>>,
}

pub async fn log(level: LogLevel, message: &str, options: &LogOptions) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        level: LogLevel,
        message: &'a str,
        location: Option<&'a str>,
        file: Option<&'a str>,
        line: Option<u32>,
        #[serde(rename = "keyValues", skip_serializing_if = "Option::is_none")]
        key_values: Option<BTreeMap<&'a str, &'a str>>,
    }
    let pairs = options.key_values.as_ref().map(|pairs| {
        pairs
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect::<BTreeMap<_, _>>()
    });
    crate::ipc::invoke_void(
        "plugin:log|log",
        &Args {
            level,
            message,
            location: None,
            file: options.file.as_deref(),
            line: options.line,
            key_values: pairs,
        },
    )
    .await
}

pub async fn error(message: &str, options: &LogOptions) -> crate::Result<()> {
    log(LogLevel::Error, message, options).await
}
pub async fn warn(message: &str, options: &LogOptions) -> crate::Result<()> {
    log(LogLevel::Warn, message, options).await
}
pub async fn info(message: &str, options: &LogOptions) -> crate::Result<()> {
    log(LogLevel::Info, message, options).await
}
pub async fn debug(message: &str, options: &LogOptions) -> crate::Result<()> {
    log(LogLevel::Debug, message, options).await
}
pub async fn trace(message: &str, options: &LogOptions) -> crate::Result<()> {
    log(LogLevel::Trace, message, options).await
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct LogRecord {
    pub level: u16,
    pub message: String,
}

/// Receives records the Rust side emits on `log://log`.
pub async fn attach_logger<F>(mut handler: F) -> crate::Result<Unlisten>
where
    F: FnMut(LogRecord) + 'static,
{
    crate::api::event::listen("log://log", move |event: Event<LogRecord>| {
        handler(event.payload);
    })
    .await
}
