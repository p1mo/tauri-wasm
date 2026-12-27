//! Rust-only access to the Tauri webview IPC bridge.
//!
//! Every binding in this crate talks to `globalThis.__TAURI_INTERNALS__`, which
//! the Tauri runtime injects into the webview. No JavaScript or TypeScript is
//! bundled, and `app.withGlobalTauri` is not required.

use std::cell::RefCell;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::rc::Rc;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::JsFuture;

use crate::Error;

fn js_err(value: JsValue) -> Error {
    if let Some(text) = value.as_string() {
        return Error::Command(text);
    }
    if let Ok(text) = js_sys::JSON::stringify(&value) {
        if let Some(text) = text.as_string() {
            return Error::Command(text);
        }
    }
    Error::Command(format!("{value:?}"))
}

fn prop(target: &JsValue, key: &str) -> Result<JsValue, Error> {
    js_sys::Reflect::get(target, &JsValue::from_str(key)).map_err(js_err)
}

fn internals() -> Result<JsValue, Error> {
    let value = prop(&js_sys::global(), "__TAURI_INTERNALS__")?;
    if value.is_undefined() || value.is_null() {
        Err(Error::NotTauri)
    } else {
        Ok(value)
    }
}

fn call(target: &JsValue, name: &str, args: &[JsValue]) -> Result<JsValue, Error> {
    let function = prop(target, name)?;
    let function: js_sys::Function = function
        .dyn_into()
        .map_err(|_| Error::Command(format!("__TAURI_INTERNALS__.{name} is not a function")))?;
    let argv = js_sys::Array::new();
    for arg in args {
        argv.push(arg);
    }
    function.apply(target, &argv).map_err(js_err)
}

/// Headers sent with one IPC call. Readable on the Rust side via `Request::headers`.
#[derive(Clone, Debug, Default)]
pub struct InvokeOptions {
    pub headers: Vec<(String, String)>,
}

impl InvokeOptions {
    fn to_js(&self) -> JsValue {
        if self.headers.is_empty() {
            return JsValue::UNDEFINED;
        }
        let headers = js_sys::Object::new();
        for (key, value) in &self.headers {
            let _ =
                js_sys::Reflect::set(&headers, &JsValue::from_str(key), &JsValue::from_str(value));
        }
        let options = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&options, &JsValue::from_str("headers"), &headers.into());
        options.into()
    }
}

async fn raw_invoke(cmd: &str, payload: JsValue, options: JsValue) -> Result<JsValue, Error> {
    let bridge = internals()?;
    let promise = call(
        &bridge,
        "invoke",
        &[JsValue::from_str(cmd), payload, options],
    )?;
    let promise: js_sys::Promise = promise
        .dyn_into()
        .map_err(|_| Error::Command(format!("invoke({cmd}) did not return a Promise")))?;
    JsFuture::from(promise).await.map_err(js_err)
}

fn to_payload<A: Serialize>(args: &A) -> Result<JsValue, Error> {
    serde_wasm_bindgen::to_value(args).map_err(|err| Error::Serde(err.to_string()))
}

fn from_payload<R: DeserializeOwned>(value: JsValue) -> Result<R, Error> {
    if value.is_undefined() || value.is_null() {
        return serde_wasm_bindgen::from_value(JsValue::NULL)
            .map_err(|err| Error::Serde(err.to_string()));
    }
    serde_wasm_bindgen::from_value(value).map_err(|err| Error::Serde(err.to_string()))
}

/// Invoke a Tauri command and deserialize the JSON response.
pub async fn invoke<R, A>(cmd: &str, args: &A) -> Result<R, Error>
where
    R: DeserializeOwned,
    A: Serialize,
{
    let raw = raw_invoke(cmd, to_payload(args)?, JsValue::UNDEFINED).await?;
    from_payload(raw)
}

/// Invoke a Tauri command with request headers.
pub async fn invoke_with<R, A>(cmd: &str, args: &A, options: &InvokeOptions) -> Result<R, Error>
where
    R: DeserializeOwned,
    A: Serialize,
{
    let raw = raw_invoke(cmd, to_payload(args)?, options.to_js()).await?;
    from_payload(raw)
}

/// Invoke a command and ignore a null/undefined response.
pub async fn invoke_void<A: Serialize>(cmd: &str, args: &A) -> Result<(), Error> {
    let _ = raw_invoke(cmd, to_payload(args)?, JsValue::UNDEFINED).await?;
    Ok(())
}

#[derive(Serialize)]
struct NoArgs {}

/// Invoke a command and return the raw JavaScript value.
pub async fn invoke_js<A: Serialize>(cmd: &str, args: &A) -> Result<JsValue, Error> {
    raw_invoke(cmd, to_payload(args)?, JsValue::UNDEFINED).await
}

/// Invoke a command that takes no arguments.
pub async fn invoke_args<R: DeserializeOwned>(cmd: &str) -> Result<R, Error> {
    invoke(cmd, &NoArgs {}).await
}

/// Invoke a command that takes no arguments and returns nothing.
pub async fn invoke_unit(cmd: &str) -> Result<(), Error> {
    invoke_void(cmd, &NoArgs {}).await
}

/// Send a raw byte body (`application/octet-stream`) instead of JSON arguments.
pub async fn invoke_raw(
    cmd: &str,
    bytes: &[u8],
    options: Option<&InvokeOptions>,
) -> Result<JsValue, Error> {
    let payload: JsValue = js_sys::Uint8Array::from(bytes).into();
    let options = options
        .map(InvokeOptions::to_js)
        .unwrap_or(JsValue::UNDEFINED);
    raw_invoke(cmd, payload, options).await
}

/// Copy a JS `ArrayBuffer` / `Uint8Array` / number array into a `Vec<u8>`.
pub fn js_bytes(value: &JsValue) -> Result<Vec<u8>, Error> {
    if let Some(buffer) = value.dyn_ref::<js_sys::ArrayBuffer>() {
        return Ok(js_sys::Uint8Array::new(buffer).to_vec());
    }
    if let Some(bytes) = value.dyn_ref::<js_sys::Uint8Array>() {
        return Ok(bytes.to_vec());
    }
    serde_wasm_bindgen::from_value(value.clone()).map_err(|err| Error::Serde(err.to_string()))
}

fn register_callback(callback: &js_sys::Function, once: bool) -> Result<u32, Error> {
    let bridge = internals()?;
    let id = call(
        &bridge,
        "transformCallback",
        &[callback.clone().into(), JsValue::from_bool(once)],
    )?;
    id.as_f64()
        .map(|id| id as u32)
        .ok_or_else(|| Error::Command("transformCallback did not return an id".into()))
}

pub(crate) fn unregister_callback(id: u32) {
    if let Ok(bridge) = internals() {
        let _ = call(
            &bridge,
            "unregisterCallback",
            &[JsValue::from_f64(id as f64)],
        );
    }
}

/// A callback id registered with `__TAURI_INTERNALS__.transformCallback`.
pub struct Callback {
    id: u32,
    _closure: Closure<dyn FnMut(JsValue)>,
}

impl Callback {
    pub fn new<F>(once: bool, handler: F) -> Result<Self, Error>
    where
        F: FnMut(JsValue) + 'static,
    {
        let closure = Closure::wrap(Box::new(handler) as Box<dyn FnMut(JsValue)>);
        let id = register_callback(closure.as_ref().unchecked_ref(), once)?;
        Ok(Self {
            id,
            _closure: closure,
        })
    }

    pub fn id(&self) -> u32 {
        self.id
    }
}

impl Drop for Callback {
    fn drop(&mut self) {
        unregister_callback(self.id);
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ChannelMessage<T> {
    End {
        #[serde(rename = "end")]
        _end: bool,
        index: u32,
    },
    Data {
        message: T,
        index: u32,
    },
}

struct ChannelState<T> {
    handler: Rc<RefCell<Box<dyn FnMut(T)>>>,
    next: u32,
    pending: HashMap<u32, T>,
    end_index: Option<u32>,
    id: u32,
    closed: bool,
}

fn channel_cleanup<T>(state: &Rc<RefCell<ChannelState<T>>>) {
    let mut state = state.borrow_mut();
    if !state.closed {
        state.closed = true;
        unregister_callback(state.id);
    }
}

fn on_channel_message<T>(state: &Rc<RefCell<ChannelState<T>>>, raw: JsValue)
where
    T: DeserializeOwned + 'static,
{
    let parsed: ChannelMessage<T> = match serde_wasm_bindgen::from_value(raw) {
        Ok(parsed) => parsed,
        Err(_) => return,
    };

    enum Step<T> {
        Cleanup,
        Deliver { queued: Vec<T>, done: bool },
    }

    let step = {
        let mut state = state.borrow_mut();
        match parsed {
            ChannelMessage::End { index, .. } => {
                if index == state.next {
                    Step::Cleanup
                } else {
                    state.end_index = Some(index);
                    Step::Deliver {
                        queued: Vec::new(),
                        done: false,
                    }
                }
            }
            ChannelMessage::Data { index, message } => {
                if index == state.next {
                    state.next += 1;
                    let mut queued = vec![message];
                    loop {
                        let index = state.next;
                        match state.pending.remove(&index) {
                            Some(next) => {
                                queued.push(next);
                                state.next += 1;
                            }
                            None => break,
                        }
                    }
                    let done = state.end_index == Some(state.next);
                    Step::Deliver { queued, done }
                } else {
                    state.pending.insert(index, message);
                    Step::Deliver {
                        queued: Vec::new(),
                        done: false,
                    }
                }
            }
        }
    };

    match step {
        Step::Cleanup => channel_cleanup(state),
        Step::Deliver { queued, done } => {
            if !queued.is_empty() {
                let handler = state.borrow().handler.clone();
                for message in queued {
                    (handler.borrow_mut())(message);
                }
            }
            if done {
                channel_cleanup(state);
            }
        }
    }
}

/// Ordered Tauri IPC channel. Serializes as `__CHANNEL__:<id>`.
pub struct Channel<T> {
    token: String,
    handler: Rc<RefCell<Box<dyn FnMut(T)>>>,
    _closure: Closure<dyn FnMut(JsValue)>,
    _marker: PhantomData<fn() -> T>,
}

impl<T> Channel<T>
where
    T: DeserializeOwned + 'static,
{
    pub fn new<F>(handler: F) -> Result<Self, Error>
    where
        F: FnMut(T) + 'static,
    {
        let handler = Rc::new(RefCell::new(Box::new(handler) as Box<dyn FnMut(T)>));
        let state = Rc::new(RefCell::new(ChannelState {
            handler: handler.clone(),
            next: 0,
            pending: HashMap::new(),
            end_index: None,
            id: 0,
            closed: false,
        }));
        let state_cb = state.clone();
        let closure = Closure::wrap(Box::new(move |raw| {
            on_channel_message(&state_cb, raw);
        }) as Box<dyn FnMut(JsValue)>);
        let id = register_callback(closure.as_ref().unchecked_ref(), false)?;
        state.borrow_mut().id = id;
        Ok(Self {
            token: format!("__CHANNEL__:{id}"),
            handler,
            _closure: closure,
            _marker: PhantomData,
        })
    }

    /// Replace the message handler. The channel id stays the same.
    pub fn set_on_message<F>(&self, handler: F)
    where
        F: FnMut(T) + 'static,
    {
        *self.handler.borrow_mut() = Box::new(handler);
    }

    /// IPC token (`__CHANNEL__:<id>`) passed to commands that take a `Channel`.
    pub fn token(&self) -> &str {
        &self.token
    }
}

impl<T> Serialize for Channel<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.token)
    }
}

impl<T> Drop for Channel<T> {
    fn drop(&mut self) {
        if let Some(id) = self
            .token
            .strip_prefix("__CHANNEL__:")
            .and_then(|id| id.parse().ok())
        {
            unregister_callback(id);
        }
    }
}

/// Listener returned by [`add_plugin_listener`].
pub struct PluginListener<T> {
    plugin: String,
    event: String,
    channel: Channel<T>,
}

impl<T> PluginListener<T>
where
    T: DeserializeOwned + 'static,
{
    pub fn id(&self) -> &str {
        self.channel.token()
    }

    pub async fn unregister(self) -> Result<(), Error> {
        let channel_id = self
            .channel
            .token()
            .strip_prefix("__CHANNEL__:")
            .unwrap_or("")
            .parse::<u32>()
            .unwrap_or(0);
        #[derive(Serialize)]
        struct Args<'a> {
            event: &'a str,
            #[serde(rename = "channelId")]
            channel_id: u32,
        }
        let args = Args {
            event: &self.event,
            channel_id,
        };
        let cmd = format!("plugin:{}|remove_listener", self.plugin);
        if invoke_void(&cmd, &args).await.is_err() {
            let legacy = format!("plugin:{}|removeListener", self.plugin);
            invoke_void(&legacy, &args).await?;
        }
        Ok(())
    }
}

/// Subscribe to a plugin event. Falls back to the camelCase command used before Tauri 2.1.
pub async fn add_plugin_listener<T, F>(
    plugin: &str,
    event: &str,
    handler: F,
) -> Result<PluginListener<T>, Error>
where
    T: DeserializeOwned + 'static,
    F: FnMut(T) + 'static,
{
    let channel = Channel::new(handler)?;
    #[derive(Serialize)]
    struct Args<'a> {
        event: &'a str,
        handler: &'a str,
    }
    let args = Args {
        event,
        handler: channel.token(),
    };
    let cmd = format!("plugin:{plugin}|register_listener");
    if invoke_void(&cmd, &args).await.is_err() {
        let legacy = format!("plugin:{plugin}|registerListener");
        invoke_void(&legacy, &args).await?;
    }
    Ok(PluginListener {
        plugin: plugin.to_string(),
        event: event.to_string(),
        channel,
    })
}

/// `true` when the page was loaded by a Tauri webview.
pub fn is_tauri() -> bool {
    prop(&js_sys::global(), "isTauri")
        .map(|value| value.is_truthy())
        .unwrap_or(false)
}

/// Convert a filesystem path into a URL the webview can load.
pub fn convert_file_src(file_path: &str, protocol: Option<&str>) -> Result<String, Error> {
    let bridge = internals()?;
    let protocol = protocol.unwrap_or("asset");
    let value = call(
        &bridge,
        "convertFileSrc",
        &[JsValue::from_str(file_path), JsValue::from_str(protocol)],
    )?;
    value
        .as_string()
        .ok_or_else(|| Error::Command("convertFileSrc did not return a string".into()))
}

pub fn current_window_label() -> Result<String, Error> {
    let metadata = prop(&internals()?, "metadata")?;
    let window = prop(&metadata, "currentWindow")?;
    prop(&window, "label")?
        .as_string()
        .ok_or_else(|| Error::Command("current window label is missing".into()))
}

pub fn current_webview_label() -> Result<String, Error> {
    let metadata = prop(&internals()?, "metadata")?;
    let webview = prop(&metadata, "currentWebview")?;
    prop(&webview, "label")?
        .as_string()
        .ok_or_else(|| Error::Command("current webview label is missing".into()))
}

pub fn current_webview_window_label() -> Result<String, Error> {
    let metadata = prop(&internals()?, "metadata")?;
    let webview = prop(&metadata, "currentWebview")?;
    if let Ok(value) = prop(&webview, "windowLabel") {
        if let Some(label) = value.as_string().filter(|label| !label.is_empty()) {
            return Ok(label);
        }
    }
    // Tauri 2 only publishes `currentWebview.label`. The owning window is `currentWindow`.
    current_window_label()
}

pub fn path_sep() -> Result<String, Error> {
    let plugins = prop(&internals()?, "plugins")?;
    let path = prop(&plugins, "path")?;
    prop(&path, "sep")?
        .as_string()
        .ok_or_else(|| Error::Command("path separator is missing".into()))
}

pub fn path_delimiter() -> Result<String, Error> {
    let plugins = prop(&internals()?, "plugins")?;
    let path = prop(&plugins, "path")?;
    prop(&path, "delimiter")?
        .as_string()
        .ok_or_else(|| Error::Command("path delimiter is missing".into()))
}

pub(crate) fn unregister_event_listener(event: &str, event_id: u32) {
    if let Ok(table) = prop(&js_sys::global(), "__TAURI_EVENT_PLUGIN_INTERNALS__") {
        let _ = call(
            &table,
            "unregisterListener",
            &[JsValue::from_str(event), JsValue::from_f64(event_id as f64)],
        );
    }
}

/// A Rust resource stored in the Tauri resource table.
#[derive(Clone, Debug)]
pub struct Resource {
    rid: u32,
}

impl Resource {
    pub fn from_rid(rid: u32) -> Self {
        Self { rid }
    }

    pub fn rid(&self) -> u32 {
        self.rid
    }

    pub async fn close(self) -> Result<(), Error> {
        #[derive(Serialize)]
        struct Args {
            rid: u32,
        }
        invoke_void("plugin:resources|close", &Args { rid: self.rid }).await
    }
}

/// Permission state returned by mobile plugins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PermissionState {
    Granted,
    Denied,
    Prompt,
    PromptWithRationale,
}

pub async fn check_permissions<T: DeserializeOwned>(plugin: &str) -> Result<T, Error> {
    invoke_args(&format!("plugin:{plugin}|check_permissions")).await
}

pub async fn request_permissions<T: DeserializeOwned>(plugin: &str) -> Result<T, Error> {
    invoke_args(&format!("plugin:{plugin}|request_permissions")).await
}
