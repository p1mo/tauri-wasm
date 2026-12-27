//! OS information. Most fields are injected by the plugin; locale and hostname are commands.

use wasm_bindgen::JsValue;

use crate::Error;

fn field(name: &str) -> crate::Result<String> {
    let table = js_sys::Reflect::get(
        &js_sys::global(),
        &JsValue::from_str("__TAURI_OS_PLUGIN_INTERNALS__"),
    )
    .map_err(Error::from)?;
    if table.is_undefined() || table.is_null() {
        return Err(Error::NotTauri);
    }
    let value = js_sys::Reflect::get(&table, &JsValue::from_str(name)).map_err(Error::from)?;
    value
        .as_string()
        .ok_or_else(|| Error::Command(format!("os.{name} is missing")))
}

pub fn eol() -> crate::Result<String> {
    field("eol")
}
pub fn platform() -> crate::Result<String> {
    field("platform")
}
pub fn version() -> crate::Result<String> {
    field("version")
}
pub fn family() -> crate::Result<String> {
    field("family")
}
pub fn os_type() -> crate::Result<String> {
    field("os_type")
}
pub fn arch() -> crate::Result<String> {
    field("arch")
}
pub fn exe_extension() -> crate::Result<String> {
    field("exe_extension")
}

pub async fn locale() -> crate::Result<Option<String>> {
    crate::ipc::invoke_args("plugin:os|locale").await
}

pub async fn hostname() -> crate::Result<String> {
    crate::ipc::invoke_args("plugin:os|hostname").await
}
