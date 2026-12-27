//! Invoke custom Tauri commands from Rust.

use serde::{Serialize, de::DeserializeOwned};

pub use crate::ipc::PermissionState;
pub use crate::ipc::{
    Channel, InvokeOptions, PluginListener, Resource, check_permissions, convert_file_src,
    is_tauri, request_permissions,
};

/// Send a command to the Tauri backend.
///
/// `args` is serialized as JSON. Pass [`Channel`] values directly; they become
/// `__CHANNEL__:<id>` tokens. For a raw byte body, use [`invoke_raw`].
pub async fn invoke<R, A>(cmd: &str, args: &A) -> crate::Result<R>
where
    R: DeserializeOwned,
    A: Serialize,
{
    crate::ipc::invoke(cmd, args).await
}

/// [`invoke`] with extra IPC headers.
pub async fn invoke_with<R, A>(cmd: &str, args: &A, options: &InvokeOptions) -> crate::Result<R>
where
    R: DeserializeOwned,
    A: Serialize,
{
    crate::ipc::invoke_with(cmd, args, options).await
}

/// Invoke a command that returns no payload.
pub async fn invoke_void<A: Serialize>(cmd: &str, args: &A) -> crate::Result<()> {
    crate::ipc::invoke_void(cmd, args).await
}

/// Send the whole request body as bytes (`application/octet-stream`).
pub async fn invoke_raw(
    cmd: &str,
    bytes: &[u8],
    options: Option<&InvokeOptions>,
) -> crate::Result<wasm_bindgen::JsValue> {
    crate::ipc::invoke_raw(cmd, bytes, options).await
}

/// Register a JavaScript callback and return the id the backend can `eval`.
pub fn transform_callback<F>(handler: F, once: bool) -> crate::Result<crate::ipc::Callback>
where
    F: FnMut(wasm_bindgen::JsValue) + 'static,
{
    crate::ipc::Callback::new(once, handler)
}
