//! Test doubles for the Tauri IPC bridge.
//!
//! `mock_ipc` replaces `__TAURI_INTERNALS__.invoke` with a Rust callback so
//! frontend code can run outside a real Tauri webview. Call [`clear_mocks`]
//! before the page unloads.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, prelude::*};

use crate::Error;

thread_local! {
    static RESTORE: RefCell<Option<JsValue>> = const { RefCell::new(None) };
}

fn set_global(key: &str, value: &JsValue) -> Result<(), Error> {
    js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str(key), value).map_err(Error::from)?;
    Ok(())
}

fn get_global(key: &str) -> Result<JsValue, Error> {
    js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str(key)).map_err(Error::from)
}

/// Replace `invoke` with `handler(cmd, args) -> JsValue`.
///
/// The handler runs on the JS thread. Return a plain value; it is wrapped in a resolved `Promise`.
pub fn mock_ipc<F>(handler: F) -> Result<(), Error>
where
    F: FnMut(String, JsValue) -> Result<JsValue, JsValue> + 'static,
{
    let handler = Rc::new(RefCell::new(handler));
    let closure = Closure::wrap(
        Box::new(move |cmd: JsValue, args: JsValue, _options: JsValue| {
            let command = cmd.as_string().unwrap_or_default();
            let result = (handler.borrow_mut())(command, args);
            let mut slot = Some(result);
            let promise = js_sys::Promise::new(&mut |resolve, reject| {
                let Some(result) = slot.take() else {
                    return;
                };
                match result {
                    Ok(value) => {
                        let _ = resolve.call1(&JsValue::NULL, &value);
                    }
                    Err(value) => {
                        let _ = reject.call1(&JsValue::NULL, &value);
                    }
                }
            });
            promise
        }) as Box<dyn FnMut(JsValue, JsValue, JsValue) -> js_sys::Promise>,
    );

    let previous = get_global("__TAURI_INTERNALS__").unwrap_or(JsValue::UNDEFINED);
    RESTORE.with(|slot| slot.borrow_mut().replace(previous.clone()));

    let internals = if previous.is_undefined() || previous.is_null() {
        js_sys::Object::new().into()
    } else {
        previous
    };
    js_sys::Reflect::set(
        &internals,
        &JsValue::from_str("invoke"),
        closure.as_ref().unchecked_ref(),
    )
    .map_err(Error::from)?;
    if js_sys::Reflect::get(&internals, &JsValue::from_str("transformCallback"))
        .ok()
        .filter(|value| !value.is_undefined())
        .is_none()
    {
        let callbacks: Rc<RefCell<Vec<JsValue>>> = Rc::new(RefCell::new(Vec::new()));
        let registry = callbacks.clone();
        let transform = Closure::wrap(Box::new(move |callback: JsValue, _once: JsValue| {
            let mut registry = registry.borrow_mut();
            registry.push(callback);
            JsValue::from_f64((registry.len() - 1) as f64)
        }) as Box<dyn FnMut(JsValue, JsValue) -> JsValue>);
        js_sys::Reflect::set(
            &internals,
            &JsValue::from_str("transformCallback"),
            transform.as_ref().unchecked_ref(),
        )
        .map_err(Error::from)?;
        transform.forget();
        let unregister = Closure::wrap(Box::new(move |id: JsValue| {
            if let Some(index) = id.as_f64() {
                if let Some(slot) = callbacks.borrow_mut().get_mut(index as usize) {
                    *slot = JsValue::UNDEFINED;
                }
            }
        }) as Box<dyn FnMut(JsValue)>);
        js_sys::Reflect::set(
            &internals,
            &JsValue::from_str("unregisterCallback"),
            unregister.as_ref().unchecked_ref(),
        )
        .map_err(Error::from)?;
        unregister.forget();
    }
    set_global("__TAURI_INTERNALS__", &internals)?;
    set_global("isTauri", &JsValue::TRUE)?;
    closure.forget();
    Ok(())
}

/// Point `metadata.currentWindow.label` and `metadata.currentWebview` at `label`.
pub fn mock_windows(label: &str) -> Result<(), Error> {
    let internals = get_global("__TAURI_INTERNALS__")?;
    let internals = if internals.is_undefined() || internals.is_null() {
        let created = JsValue::from(js_sys::Object::new());
        set_global("__TAURI_INTERNALS__", &created)?;
        created
    } else {
        internals
    };
    let metadata = js_sys::Object::new();
    let window = js_sys::Object::new();
    let webview = js_sys::Object::new();
    js_sys::Reflect::set(
        &window,
        &JsValue::from_str("label"),
        &JsValue::from_str(label),
    )
    .map_err(Error::from)?;
    js_sys::Reflect::set(
        &webview,
        &JsValue::from_str("label"),
        &JsValue::from_str(label),
    )
    .map_err(Error::from)?;
    js_sys::Reflect::set(
        &webview,
        &JsValue::from_str("windowLabel"),
        &JsValue::from_str(label),
    )
    .map_err(Error::from)?;
    js_sys::Reflect::set(&metadata, &JsValue::from_str("currentWindow"), &window)
        .map_err(Error::from)?;
    js_sys::Reflect::set(&metadata, &JsValue::from_str("currentWebview"), &webview)
        .map_err(Error::from)?;
    js_sys::Reflect::set(&internals, &JsValue::from_str("metadata"), &metadata)
        .map_err(Error::from)?;
    Ok(())
}

/// Install a `convertFileSrc` that builds `protocol://localhost/<path>`.
pub fn mock_convert_file_src(protocol_scheme: &str) -> Result<(), Error> {
    let internals = get_global("__TAURI_INTERNALS__")?;
    let scheme = protocol_scheme.to_string();
    let closure = Closure::wrap(Box::new(move |path: JsValue, protocol: JsValue| {
        let path = path.as_string().unwrap_or_default();
        let protocol = protocol.as_string().unwrap_or_else(|| "asset".into());
        let encoded = js_sys::encode_uri_component(&path);
        JsValue::from_str(&format!("{scheme}://{protocol}.localhost/{encoded}"))
    }) as Box<dyn FnMut(JsValue, JsValue) -> JsValue>);
    js_sys::Reflect::set(
        &internals,
        &JsValue::from_str("convertFileSrc"),
        closure.as_ref().unchecked_ref(),
    )
    .map_err(Error::from)?;
    closure.forget();
    Ok(())
}

/// Restore the internals object captured by the first [`mock_ipc`] call.
pub fn clear_mocks() -> Result<(), Error> {
    let previous = RESTORE.with(|slot| slot.borrow_mut().take());
    if let Some(previous) = previous {
        if previous.is_undefined() {
            let _ = js_sys::Reflect::delete_property(
                &js_sys::global(),
                &JsValue::from_str("__TAURI_INTERNALS__"),
            );
        } else {
            set_global("__TAURI_INTERNALS__", &previous)?;
        }
    }
    let _ = js_sys::Reflect::delete_property(&js_sys::global(), &JsValue::from_str("isTauri"));
    Ok(())
}
