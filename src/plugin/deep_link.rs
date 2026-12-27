//! Deep-link protocol registration.
//!
//! `on_open_url` listens for the `deep-link://new-url` event. That requires the `event` feature,
//! which this plugin feature enables.

use serde::Serialize;

use crate::api::event::{Event, Unlisten};

pub async fn get_current() -> crate::Result<Option<Vec<String>>> {
    crate::ipc::invoke_args("plugin:deep-link|get_current").await
}

pub async fn register(protocol: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        protocol: &'a str,
    }
    crate::ipc::invoke_void("plugin:deep-link|register", &Args { protocol }).await
}

pub async fn unregister(protocol: &str) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a> {
        protocol: &'a str,
    }
    crate::ipc::invoke_void("plugin:deep-link|unregister", &Args { protocol }).await
}

pub async fn is_registered(protocol: &str) -> crate::Result<bool> {
    #[derive(Serialize)]
    struct Args<'a> {
        protocol: &'a str,
    }
    crate::ipc::invoke("plugin:deep-link|is_registered", &Args { protocol }).await
}

/// Run `handler` each time the OS opens this app with a URL while it is running.
pub async fn on_open_url<F>(handler: F) -> crate::Result<Unlisten>
where
    F: FnMut(Event<Vec<String>>) + 'static,
{
    crate::api::event::listen("deep-link://new-url", handler).await
}
