//! Listen to and emit Tauri events.

use futures::{Stream, StreamExt, channel::mpsc};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::ipc::{self, Callback};

/// Built-in event names emitted by Tauri.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TauriEvent {
    WindowResized,
    WindowMoved,
    WindowCloseRequested,
    WindowDestroyed,
    WindowFocus,
    WindowBlur,
    WindowScaleFactorChanged,
    WindowThemeChanged,
    WindowCreated,
    WebviewCreated,
    DragEnter,
    DragOver,
    DragDrop,
    DragLeave,
}

impl TauriEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WindowResized => "tauri://resize",
            Self::WindowMoved => "tauri://move",
            Self::WindowCloseRequested => "tauri://close-requested",
            Self::WindowDestroyed => "tauri://destroyed",
            Self::WindowFocus => "tauri://focus",
            Self::WindowBlur => "tauri://blur",
            Self::WindowScaleFactorChanged => "tauri://scale-change",
            Self::WindowThemeChanged => "tauri://theme-changed",
            Self::WindowCreated => "tauri://window-created",
            Self::WebviewCreated => "tauri://webview-created",
            Self::DragEnter => "tauri://drag-enter",
            Self::DragOver => "tauri://drag-over",
            Self::DragDrop => "tauri://drag-drop",
            Self::DragLeave => "tauri://drag-leave",
        }
    }
}

impl AsRef<str> for TauriEvent {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Where an event is delivered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum EventTarget {
    Any,
    AnyLabel { label: String },
    App,
    Window { label: String },
    Webview { label: String },
    WebviewWindow { label: String },
}

impl EventTarget {
    pub fn any_label(label: impl Into<String>) -> Self {
        Self::AnyLabel {
            label: label.into(),
        }
    }

    pub fn window(label: impl Into<String>) -> Self {
        Self::Window {
            label: label.into(),
        }
    }

    pub fn webview(label: impl Into<String>) -> Self {
        Self::Webview {
            label: label.into(),
        }
    }
}

/// An event delivered to a listener.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Event<T> {
    pub event: String,
    pub id: i64,
    pub payload: T,
}

#[derive(Clone, Debug)]
pub struct EventOptions {
    pub target: EventTarget,
}

impl Default for EventOptions {
    fn default() -> Self {
        Self {
            target: EventTarget::Any,
        }
    }
}

enum UnlistenKind {
    Ipc {
        event: String,
        id: u32,
        _callback: Callback,
    },
    Local(Option<Box<dyn FnOnce()>>),
}

/// Stops a listener when unregistered or dropped.
pub struct Unlisten {
    kind: UnlistenKind,
}

impl Unlisten {
    pub(crate) fn local(remove: impl FnOnce() + 'static) -> Self {
        Self {
            kind: UnlistenKind::Local(Some(Box::new(remove))),
        }
    }

    pub async fn unregister(mut self) -> crate::Result<()> {
        self.detach().await
    }

    async fn detach(&mut self) -> crate::Result<()> {
        match std::mem::replace(&mut self.kind, UnlistenKind::Local(None)) {
            UnlistenKind::Local(Some(remove)) => {
                remove();
                Ok(())
            }
            UnlistenKind::Local(None) => Ok(()),
            UnlistenKind::Ipc { event, id, .. } => {
                ipc::unregister_event_listener(&event, id);
                #[derive(Serialize)]
                struct Args {
                    event: String,
                    #[serde(rename = "eventId")]
                    event_id: u32,
                }
                ipc::invoke_void(
                    "plugin:event|unlisten",
                    &Args {
                        event,
                        event_id: id,
                    },
                )
                .await
            }
        }
    }
}

impl Drop for Unlisten {
    fn drop(&mut self) {
        match std::mem::replace(&mut self.kind, UnlistenKind::Local(None)) {
            UnlistenKind::Local(Some(remove)) => remove(),
            UnlistenKind::Local(None) => {}
            UnlistenKind::Ipc { event, id, .. } => {
                ipc::unregister_event_listener(&event, id);
                wasm_bindgen_futures::spawn_local(async move {
                    #[derive(Serialize)]
                    struct Args {
                        event: String,
                        #[serde(rename = "eventId")]
                        event_id: u32,
                    }
                    let _ = ipc::invoke_void(
                        "plugin:event|unlisten",
                        &Args {
                            event,
                            event_id: id,
                        },
                    )
                    .await;
                });
            }
        }
    }
}

fn event_name(event: impl AsRef<str>) -> String {
    event.as_ref().to_string()
}

/// Listen until [`Unlisten`] is dropped or [`Unlisten::unregister`] is called.
pub async fn listen<T, F>(event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten>
where
    T: DeserializeOwned + 'static,
    F: FnMut(Event<T>) + 'static,
{
    listen_with(event, handler, EventOptions::default()).await
}

pub async fn listen_with<T, F>(
    event: impl AsRef<str>,
    mut handler: F,
    options: EventOptions,
) -> crate::Result<Unlisten>
where
    T: DeserializeOwned + 'static,
    F: FnMut(Event<T>) + 'static,
{
    let event = event_name(event);
    let callback = Callback::new(false, move |raw| {
        if let Ok(event) = serde_wasm_bindgen::from_value::<Event<T>>(raw) {
            handler(event);
        }
    })?;
    #[derive(Serialize)]
    struct Args<'a> {
        event: &'a str,
        target: &'a EventTarget,
        handler: u32,
    }
    let id: f64 = ipc::invoke(
        "plugin:event|listen",
        &Args {
            event: &event,
            target: &options.target,
            handler: callback.id(),
        },
    )
    .await?;
    Ok(Unlisten {
        kind: UnlistenKind::Ipc {
            event,
            id: id as u32,
            _callback: callback,
        },
    })
}

/// Listen for a single event.
pub async fn once<T, F>(event: impl AsRef<str>, handler: F) -> crate::Result<Unlisten>
where
    T: DeserializeOwned + 'static,
    F: FnMut(Event<T>) + 'static,
{
    once_with(event, handler, EventOptions::default()).await
}

pub async fn once_with<T, F>(
    event: impl AsRef<str>,
    mut handler: F,
    options: EventOptions,
) -> crate::Result<Unlisten>
where
    T: DeserializeOwned + 'static,
    F: FnMut(Event<T>) + 'static,
{
    let event_for_handler = event_name(&event);
    listen_with(
        event,
        move |event: Event<T>| {
            let name = event_for_handler.clone();
            let id = event.id;
            handler(event);
            wasm_bindgen_futures::spawn_local(async move {
                ipc::unregister_event_listener(&name, id as u32);
                #[derive(Serialize)]
                struct Args {
                    event: String,
                    #[serde(rename = "eventId")]
                    event_id: u32,
                }
                let _ = ipc::invoke_void(
                    "plugin:event|unlisten",
                    &Args {
                        event: name,
                        event_id: id as u32,
                    },
                )
                .await;
            });
        },
        options,
    )
    .await
}

/// Emit an event to every target.
pub async fn emit<T: Serialize>(event: impl AsRef<str>, payload: &T) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a, T> {
        event: &'a str,
        payload: &'a T,
    }
    ipc::invoke_void(
        "plugin:event|emit",
        &Args {
            event: event.as_ref(),
            payload,
        },
    )
    .await
}

/// Emit an event to one target. A string target means `{ kind: "AnyLabel", label }`.
pub async fn emit_to<T: Serialize>(
    target: impl Into<EmitTarget>,
    event: impl AsRef<str>,
    payload: &T,
) -> crate::Result<()> {
    #[derive(Serialize)]
    struct Args<'a, T> {
        target: &'a EventTarget,
        event: &'a str,
        payload: &'a T,
    }
    let target = target.into().0;
    ipc::invoke_void(
        "plugin:event|emit_to",
        &Args {
            target: &target,
            event: event.as_ref(),
            payload,
        },
    )
    .await
}

pub struct EmitTarget(EventTarget);

impl From<EventTarget> for EmitTarget {
    fn from(target: EventTarget) -> Self {
        Self(target)
    }
}

impl From<&str> for EmitTarget {
    fn from(label: &str) -> Self {
        Self(EventTarget::AnyLabel {
            label: label.to_string(),
        })
    }
}

impl From<String> for EmitTarget {
    fn from(label: String) -> Self {
        Self(EventTarget::AnyLabel { label })
    }
}

/// Listen and expose the events as a [`Stream`]. The listener is removed when the stream is dropped.
pub async fn listen_stream<T>(event: impl AsRef<str>) -> crate::Result<impl Stream<Item = Event<T>>>
where
    T: DeserializeOwned + 'static,
{
    let (tx, rx) = mpsc::unbounded();
    let unlisten = listen(event, move |event| {
        let _ = tx.unbounded_send(event);
    })
    .await?;
    Ok(ListenStream { rx, unlisten })
}

struct ListenStream<T> {
    rx: mpsc::UnboundedReceiver<T>,
    unlisten: Unlisten,
}

impl<T> Stream for ListenStream<T> {
    type Item = T;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        self.rx.poll_next_unpin(cx)
    }
}

impl<T> Drop for ListenStream<T> {
    fn drop(&mut self) {
        let mut replacement = Unlisten::local(|| {});
        std::mem::swap(&mut self.unlisten, &mut replacement);
        drop(replacement);
    }
}
