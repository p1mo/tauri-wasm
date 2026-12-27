//! End-to-end coverage of the public API and every plugin.
//!
//! A fake `__TAURI_INTERNALS__` records each command and returns a payload in
//! the shape Tauri 2.13 would send. The test calls the real Rust functions, so
//! argument serialization and response parsing both run.

use std::cell::RefCell;

use serde_json::{Value, json};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

use crate::api::dpi::{LogicalPosition, LogicalSize, Size};
use crate::api::event::{self, EventTarget};
use crate::api::image::Image;
use crate::api::menu::{CheckMenuItemOptions, MenuItem, MenuItemOptions, MenuOptions};
use crate::api::mocks;
use crate::api::path;
use crate::api::tray::{TrayIcon, TrayIconOptions};
use crate::api::webview::{Webview, WebviewOptions};
use crate::api::webview_window::{WebviewWindow, WebviewWindowConfig};
use crate::api::window::{
    CursorIcon, ImageRef, ProgressBarState, ResizeDirection, UserAttentionType, Window,
    WindowOptions,
};
use crate::plugin::dialog::{
    self, MessageButtons, MessageOptions, OpenDialogOptions, SaveDialogOptions,
};
use crate::plugin::fs::{self, OpenOptions, SeekMode, WatchOptions};
use crate::plugin::geolocation::{self, PositionOptions};
use crate::plugin::http::{self, Request};
use crate::plugin::nfc::{self, Record, ScanKind, ScanOptions, TypeNameFormat};
use crate::plugin::notification::{
    self, Action, ActionType, Channel as NotifyChannel, NotificationOptions,
};
use crate::plugin::shell::{self, Command};
use crate::plugin::sql::Database;
use crate::plugin::store::{self, Store};
use crate::plugin::stronghold::{self, Location};
use crate::plugin::updater::{self, CheckOptions};
use crate::plugin::upload::{self, HttpMethod};
use crate::plugin::websocket::Message;
use crate::{BaseDirectory, Theme, convert_file_src, is_tauri};

thread_local! {
    static CALLS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

fn install() {
    CALLS.with(|calls| calls.borrow_mut().clear());
    mocks::mock_ipc(|cmd, args| {
        let rendered = js_sys::JSON::stringify(&args)
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_default();
        CALLS.with(|calls| calls.borrow_mut().push((cmd.clone(), rendered)));
        Ok(reply(&cmd))
    })
    .unwrap();
    mocks::mock_windows("main").unwrap();
    mocks::mock_convert_file_src("asset").unwrap();

    let internals =
        js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("__TAURI_INTERNALS__")).unwrap();
    let plugins = js_sys::Object::new();
    let path_plugin = js_sys::Object::new();
    let _ = js_sys::Reflect::set(
        &path_plugin,
        &JsValue::from_str("sep"),
        &JsValue::from_str("/"),
    );
    let _ = js_sys::Reflect::set(
        &path_plugin,
        &JsValue::from_str("delimiter"),
        &JsValue::from_str(":"),
    );
    let _ = js_sys::Reflect::set(&plugins, &JsValue::from_str("path"), &path_plugin.into());
    let _ = js_sys::Reflect::set(&internals, &JsValue::from_str("plugins"), &plugins.into());

    let os = js_sys::Object::new();
    for (key, value) in [
        ("eol", "\n"),
        ("platform", "linux"),
        ("version", "6.8.0"),
        ("family", "unix"),
        ("os_type", "Linux"),
        ("arch", "x86_64"),
        ("exe_extension", ""),
    ] {
        let _ = js_sys::Reflect::set(&os, &JsValue::from_str(key), &JsValue::from_str(value));
    }
    let _ = js_sys::Reflect::set(
        &js_sys::global(),
        &JsValue::from_str("__TAURI_OS_PLUGIN_INTERNALS__"),
        &os.into(),
    );
}

fn calls() -> Vec<(String, String)> {
    CALLS.with(|calls| calls.borrow().clone())
}

fn saw(cmd: &str) -> bool {
    calls().iter().any(|(name, _)| name == cmd)
}

fn args_of(cmd: &str) -> String {
    calls()
        .into_iter()
        .find(|(name, _)| name == cmd)
        .map(|(_, args)| args)
        .unwrap_or_default()
}

fn require(cmd: &str) {
    assert!(saw(cmd), "missing IPC command {cmd}");
}

fn json_value(value: Value) -> JsValue {
    let text = serde_json::to_string(&value).expect("fixture json");
    js_sys::JSON::parse(&text).unwrap_or(JsValue::NULL)
}

fn text(value: &str) -> JsValue {
    JsValue::from_str(value)
}

fn bytes(data: &[u8]) -> JsValue {
    js_sys::Uint8Array::from(data).into()
}

fn file_info() -> Value {
    json!({
        "isFile": true,
        "isDirectory": false,
        "isSymlink": false,
        "size": 12,
        "mtime": 1,
        "atime": 1,
        "birthtime": 1,
        "readonly": false,
        "fileAttributes": 0,
        "dev": 1,
        "ino": 1,
        "mode": 420,
        "nlink": 1,
        "uid": 0,
        "gid": 0,
        "rdev": 0,
        "blksize": 4096,
        "blocks": 1
    })
}

fn monitor() -> Value {
    json!({
        "name": "DP-1",
        "size": { "width": 1920.0, "height": 1080.0 },
        "position": { "x": 0.0, "y": 0.0 },
        "workArea": {
            "position": { "x": 0.0, "y": 0.0 },
            "size": { "width": 1920.0, "height": 1040.0 }
        },
        "scaleFactor": 1.0
    })
}

fn position() -> Value {
    json!({
        "timestamp": 1_700_000_000_000.0,
        "coords": {
            "latitude": 52.5,
            "longitude": 13.4,
            "accuracy": 5.0,
            "altitudeAccuracy": null,
            "altitude": null,
            "speed": null,
            "heading": null
        }
    })
}

fn reply(cmd: &str) -> JsValue {
    match cmd {
        "plugin:app|version" | "plugin:app|tauri_version" => text("2.13.1"),
        "plugin:app|name" => text("Demo"),
        "plugin:app|identifier" => text("app.demo"),
        "plugin:app|bundle_type" => text("deb"),
        "plugin:app|supports_multiple_windows" => JsValue::TRUE,
        "plugin:app|fetch_data_store_identifiers" | "plugin:app|fetch_profile_identifiers" => {
            json_value(json!([[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]]))
        }
        "plugin:app|default_window_icon" => JsValue::NULL,
        "plugin:event|listen" => JsValue::from_f64(4.0),
        "plugin:image|new" | "plugin:image|from_bytes" | "plugin:image|from_path" => {
            JsValue::from_f64(5.0)
        }
        "plugin:image|rgba" => json_value(json!([1, 2, 3, 255])),
        "plugin:image|size" => json_value(json!({ "width": 1, "height": 1 })),
        "plugin:menu|new" | "plugin:tray|new" => json_value(json!([6.0, "main"])),
        "plugin:menu|text" => text("File"),
        "plugin:menu|is_enabled" | "plugin:menu|is_checked" => JsValue::TRUE,
        "plugin:tray|get_by_id" => JsValue::from_f64(6.0),
        "plugin:window|get_all_windows" => json_value(json!(["main"])),
        "plugin:window|scale_factor" => JsValue::from_f64(2.0),
        "plugin:window|inner_position"
        | "plugin:window|outer_position"
        | "plugin:window|cursor_position" => json_value(json!({ "x": 10.0, "y": 20.0 })),
        "plugin:window|inner_size" | "plugin:window|outer_size" => {
            json_value(json!({ "width": 800.0, "height": 600.0 }))
        }
        "plugin:window|title"
        | "plugin:window|activity_name"
        | "plugin:window|scene_identifier" => text("Demo"),
        "plugin:window|theme" => text("dark"),
        "plugin:window|current_monitor"
        | "plugin:window|primary_monitor"
        | "plugin:window|monitor_from_point" => json_value(monitor()),
        "plugin:window|available_monitors" => json_value(json!([monitor()])),
        "plugin:path|is_absolute" => JsValue::TRUE,
        "plugin:fs|read" => bytes(&[b'h', b'i', 0, 0, 0, 0, 0, 0, 0, 2]),
        "plugin:fs|read_file" | "plugin:fs|read_text_file" => bytes(b"hello"),
        "plugin:fs|read_text_file_lines_next" => bytes(&[]),
        "plugin:fs|read_text_file_lines"
        | "plugin:fs|open"
        | "plugin:fs|create"
        | "plugin:fs|watch" => JsValue::from_f64(15.0),
        "plugin:fs|read_dir" => json_value(json!([{
            "name": "notes.txt",
            "isDirectory": false,
            "isFile": true,
            "isSymlink": false
        }])),
        "plugin:fs|stat" | "plugin:fs|lstat" | "plugin:fs|fstat" => json_value(file_info()),
        "plugin:fs|exists" => JsValue::TRUE,
        "plugin:fs|size" | "plugin:fs|seek" | "plugin:fs|write" => JsValue::from_f64(2.0),
        "plugin:dialog|open" => text("/tmp/notes.txt"),
        "plugin:dialog|save" => text("/tmp/out.txt"),
        "plugin:dialog|message" => {
            let args = CALLS.with(|calls| {
                calls
                    .borrow()
                    .iter()
                    .rev()
                    .find(|(name, _)| name == "plugin:dialog|message")
                    .map(|(_, args)| args.clone())
                    .unwrap_or_default()
            });
            if args.contains("YesNo") {
                text("Yes")
            } else {
                text("Ok")
            }
        }
        "plugin:http|fetch" => JsValue::from_f64(7.0),
        "plugin:http|fetch_send" => json_value(json!({
            "status": 200,
            "statusText": "OK",
            "headers": [["content-type", "text/plain"]],
            "url": "https://example.test/hi",
            "rid": 21.0
        })),
        "plugin:http|fetch_read_body" => bytes(&[b'h', b'i', 1]),
        "plugin:shell|execute" => json_value(json!({
            "code": 0,
            "signal": null,
            "stdout": "ok",
            "stderr": ""
        })),
        "plugin:shell|spawn" => JsValue::from_f64(42.0),
        "plugin:sql|load" => text("sqlite:demo.db"),
        "plugin:sql|execute" => json_value(json!([1, 1])),
        "plugin:sql|select" => json_value(json!([{ "n": 1 }])),
        "plugin:sql|close" => JsValue::TRUE,
        "plugin:store|load" | "plugin:store|get_store" => JsValue::from_f64(9.0),
        "plugin:store|get" => json_value(json!(["stored", true])),
        "plugin:store|has" | "plugin:store|delete" => JsValue::TRUE,
        "plugin:store|keys" => json_value(json!(["token"])),
        "plugin:store|values" => json_value(json!(["stored"])),
        "plugin:store|entries" => json_value(json!([["token", "stored"]])),
        "plugin:store|length" => JsValue::from_f64(1.0),
        "plugin:updater|check" => json_value(json!({
            "rid": 8.0,
            "currentVersion": "0.1.0",
            "version": "0.2.0",
            "date": "2026-12-01",
            "body": "notes",
            "rawJson": {}
        })),
        "plugin:updater|download" => JsValue::from_f64(9.0),
        "plugin:websocket|connect" => JsValue::from_f64(11.0),
        "plugin:upload|upload" => text("https://example.test/done"),
        "plugin:clipboard-manager|read_text" => text("clip"),
        "plugin:clipboard-manager|read_image" => JsValue::from_f64(13.0),
        "plugin:os|locale" => text("en-US"),
        "plugin:os|hostname" => text("ci"),
        "plugin:window-state|filename" => text(".window-state.json"),
        "plugin:deep-link|get_current" => json_value(json!(["demo://open"])),
        "plugin:deep-link|is_registered"
        | "plugin:global-shortcut|is_registered"
        | "plugin:autostart|is_enabled" => JsValue::TRUE,
        "plugin:nfc|is_available" => json_value(json!({ "available": true })),
        "plugin:nfc|scan"
        | "plugin:cli|cli_matches"
        | "plugin:haptics|vibrate"
        | "plugin:haptics|impact_feedback"
        | "plugin:haptics|notification_feedback"
        | "plugin:haptics|selection_feedback"
        | "plugin:biometric|status"
        | "plugin:biometric|authenticate"
        | "plugin:biometric|biometric_cipher"
        | "plugin:barcode-scanner|scan"
        | "plugin:barcode-scanner|check_permissions"
        | "plugin:barcode-scanner|request_permissions" => json_value(json!({ "ok": true })),
        "plugin:geolocation|get_current_position" => json_value(position()),
        "plugin:geolocation|check_permissions" | "plugin:geolocation|request_permissions" => {
            json_value(json!({
                "location": "granted",
                "coarseLocation": "granted"
            }))
        }
        "plugin:notification|is_permission_granted" => JsValue::TRUE,
        "plugin:notification|request_permission" => text("granted"),
        "plugin:notification|get_pending"
        | "plugin:notification|get_active"
        | "plugin:notification|list_channels" => json_value(json!([])),
        "plugin:stronghold|get_store_record"
        | "plugin:stronghold|remove_store_record"
        | "plugin:stronghold|execute_procedure" => json_value(json!([1, 2, 3])),
        other if other.starts_with("plugin:window|is_") => JsValue::TRUE,
        other if other.starts_with("plugin:path|") => text("/tmp/demo"),
        _ => JsValue::NULL,
    }
}

fn expect<T>(label: &str, result: crate::Result<T>) -> T {
    result.unwrap_or_else(|err| panic!("{label}: {err}"))
}

#[wasm_bindgen_test]
async fn api_and_plugins_round_trip() {
    install();
    assert!(is_tauri());
    assert_eq!(
        convert_file_src("/tmp/notes.txt", None).unwrap(),
        "asset://asset.localhost/%2Ftmp%2Fnotes.txt"
    );
    assert_eq!(path::sep().unwrap(), "/");
    assert_eq!(path::delimiter().unwrap(), ":");
    assert_eq!(crate::api::window::current_window().unwrap().label, "main");

    let name = expect("app name", crate::api::app::get_name().await);
    assert_eq!(name, "Demo");
    let version = expect("app version", crate::api::app::get_version().await);
    assert_eq!(version.to_string(), "2.13.1");
    expect("tauri version", crate::api::app::get_tauri_version().await);
    expect("identifier", crate::api::app::get_identifier().await);
    expect("bundle", crate::api::app::get_bundle_type().await);
    assert!(expect(
        "multi window",
        crate::api::app::supports_multiple_windows().await
    ));
    assert_eq!(
        expect(
            "profiles",
            crate::api::app::fetch_profile_identifiers().await
        )
        .len(),
        1
    );
    expect(
        "data stores",
        crate::api::app::fetch_data_store_identifiers().await,
    );
    expect(
        "remove profile",
        crate::api::app::remove_profile([0; 16]).await,
    );
    expect(
        "remove store",
        crate::api::app::remove_data_store([1; 16]).await,
    );
    assert!(expect("icon", crate::api::app::default_window_icon().await).is_none());
    expect("theme", crate::api::app::set_theme(Some(Theme::Dark)).await);
    expect("dock", crate::api::app::set_dock_visibility(true).await);
    expect("show", crate::api::app::show().await);
    expect("hide", crate::api::app::hide().await);
    let _back = expect("back", crate::api::app::on_back_button_press(|_| {}).await);
    expect("exit", crate::api::app::exit(0).await);

    let echoed: String = expect(
        "core invoke",
        crate::api::core::invoke("plugin:app|name", &json!({})).await,
    );
    assert_eq!(echoed, "Demo");
    expect(
        "core void",
        crate::api::core::invoke_void("plugin:app|app_show", &json!({})).await,
    );

    let unlisten = expect(
        "listen",
        event::listen("app://ready", |_event: event::Event<String>| {}).await,
    );
    expect(
        "once",
        event::once("app://once", |_event: event::Event<u32>| {}).await,
    );
    expect("emit", event::emit("app://ready", &"ok").await);
    expect(
        "emit_to",
        event::emit_to(EventTarget::window("main"), "app://ready", &1).await,
    );
    let stream = expect(
        "stream",
        event::listen_stream::<String>("app://stream").await,
    );
    drop(stream);
    drop(unlisten);

    for (label, dir) in [
        ("audio", path::audio_dir().await),
        ("cache", path::cache_dir().await),
        ("config", path::config_dir().await),
        ("data", path::data_dir().await),
        ("desktop", path::desktop_dir().await),
        ("document", path::document_dir().await),
        ("download", path::download_dir().await),
        ("home", path::home_dir().await),
        ("picture", path::picture_dir().await),
        ("public", path::public_dir().await),
        ("video", path::video_dir().await),
        ("resource", path::resource_dir().await),
        ("temp", path::temp_dir().await),
        ("app config", path::app_config_dir().await),
        ("app data", path::app_data_dir().await),
        ("app local", path::app_local_data_dir().await),
        ("app cache", path::app_cache_dir().await),
        ("app log", path::app_log_dir().await),
        ("local data", path::local_data_dir().await),
        ("executable", path::executable_dir().await),
        ("font", path::font_dir().await),
        ("runtime", path::runtime_dir().await),
        ("template", path::template_dir().await),
    ] {
        assert_eq!(expect(label, dir), "/tmp/demo");
    }
    expect("resolve resource", path::resolve_resource("icon.png").await);
    expect("external bin", path::resolve_external_bin("sidecar").await);
    expect("resolve", path::resolve(["/tmp", "demo"]).await);
    expect("normalize", path::normalize("/tmp/../demo").await);
    expect("join", path::join(["/tmp", "demo"]).await);
    expect("dirname", path::dirname("/tmp/demo").await);
    expect("extname", path::extname("notes.txt").await);
    expect("basename", path::basename("notes.txt", Some(".txt")).await);
    assert!(expect("absolute", path::is_absolute("/tmp").await));

    let image = expect("image", Image::new(&[1, 2, 3, 255], 1, 1).await);
    expect("image bytes", Image::from_bytes(&[1, 2, 3]).await);
    expect("image path", Image::from_path("icon.png").await);
    assert_eq!(expect("rgba", image.rgba().await), vec![1, 2, 3, 255]);
    assert_eq!(expect("image size", image.size().await).width, 1);
    expect("image close", image.close().await);

    let window = expect(
        "create window",
        Window::create(
            "main",
            WindowOptions {
                title: Some("Demo".into()),
                ..WindowOptions::default()
            },
        )
        .await,
    );
    assert_eq!(expect("all windows", Window::get_all().await).len(), 1);
    assert!(expect("by label", Window::get_by_label("main").await).is_some());
    assert!(expect("focused window", Window::get_focused().await).is_some());
    assert_eq!(expect("scale", window.scale_factor().await), 2.0);
    expect("inner pos", window.inner_position().await);
    expect("outer pos", window.outer_position().await);
    expect("inner size", window.inner_size().await);
    expect("outer size", window.outer_size().await);
    assert!(expect("fullscreen?", window.is_fullscreen().await));
    assert!(expect("minimized?", window.is_minimized().await));
    assert!(expect("maximized?", window.is_maximized().await));
    assert!(expect("focused?", window.is_focused().await));
    assert!(expect("decorated?", window.is_decorated().await));
    assert!(expect("resizable?", window.is_resizable().await));
    assert!(expect("maximizable?", window.is_maximizable().await));
    assert!(expect("minimizable?", window.is_minimizable().await));
    assert!(expect("closable?", window.is_closable().await));
    assert!(expect("visible?", window.is_visible().await));
    assert!(expect("enabled?", window.is_enabled().await));
    assert_eq!(expect("title", window.title().await), "Demo");
    assert_eq!(expect("win theme", window.theme().await), Some(Theme::Dark));
    expect("always on top?", window.is_always_on_top().await);
    expect("activity", window.activity_name().await);
    expect("scene", window.scene_identifier().await);
    expect("center", window.center().await);
    expect(
        "attention",
        window
            .request_user_attention(Some(UserAttentionType::Informational))
            .await,
    );
    expect("set resizable", window.set_resizable(true).await);
    expect("set enabled", window.set_enabled(true).await);
    expect("set maximizable", window.set_maximizable(true).await);
    expect("set minimizable", window.set_minimizable(true).await);
    expect("set closable", window.set_closable(true).await);
    expect("set title", window.set_title("Demo").await);
    expect("maximize", window.maximize().await);
    expect("unmaximize", window.unmaximize().await);
    expect("toggle", window.toggle_maximize().await);
    expect("minimize", window.minimize().await);
    expect("unminimize", window.unminimize().await);
    expect("win show", window.show().await);
    expect("win hide", window.hide().await);
    expect("decorations", window.set_decorations(true).await);
    expect("shadow", window.set_shadow(true).await);
    expect("effects", window.set_effects(None).await);
    expect("clear effects", window.clear_effects().await);
    expect("on top", window.set_always_on_top(true).await);
    expect("on bottom", window.set_always_on_bottom(false).await);
    expect("protected", window.set_content_protected(false).await);
    expect(
        "set size",
        window.set_size(LogicalSize::new(800.0, 600.0)).await,
    );
    expect(
        "min size",
        window
            .set_min_size(Some(LogicalSize::new(100.0, 100.0).into()))
            .await,
    );
    expect("max size", window.set_max_size(None::<Size>).await);
    expect(
        "position",
        window.set_position(LogicalPosition::new(0.0, 0.0)).await,
    );
    expect("fullscreen", window.set_fullscreen(false).await);
    expect(
        "fullscreen monitor",
        window
            .set_fullscreen_on_monitor(LogicalPosition::new(0.0, 0.0))
            .await,
    );
    expect(
        "simple fullscreen",
        window.set_simple_fullscreen(false).await,
    );
    expect("focus", window.set_focus().await);
    expect("focusable", window.set_focusable(true).await);
    expect("icon", window.set_icon(&ImageRef::Path("icon.png")).await);
    expect("taskbar", window.set_skip_taskbar(false).await);
    expect("cursor grab", window.set_cursor_grab(false).await);
    expect("cursor visible", window.set_cursor_visible(true).await);
    expect(
        "cursor icon",
        window.set_cursor_icon(CursorIcon::Default).await,
    );
    expect("bg", window.set_background_color(None).await);
    expect(
        "cursor pos",
        window
            .set_cursor_position(LogicalPosition::new(1.0, 1.0))
            .await,
    );
    expect(
        "ignore cursor",
        window.set_ignore_cursor_events(false).await,
    );
    expect("drag", window.start_dragging().await);
    expect(
        "resize drag",
        window.start_resize_dragging(ResizeDirection::East).await,
    );
    expect("badge count", window.set_badge_count(Some(1)).await);
    expect("badge label", window.set_badge_label(Some("1")).await);
    expect(
        "overlay",
        window.set_overlay_icon(Some(&ImageRef::Resource(5))).await,
    );
    expect(
        "progress",
        window.set_progress_bar(ProgressBarState::default()).await,
    );
    expect(
        "workspaces",
        window.set_visible_on_all_workspaces(false).await,
    );
    expect(
        "titlebar",
        window
            .set_title_bar_style(crate::TitleBarStyle::Visible)
            .await,
    );
    expect("set theme", window.set_theme(Some(Theme::Dark)).await);
    expect(
        "listen win",
        window
            .listen("custom", |_event: event::Event<String>| {})
            .await,
    );
    expect("emit win", window.emit("custom", &"ok").await);
    expect("resized", window.on_resized(|_| {}).await);
    expect("moved", window.on_moved(|_| {}).await);
    expect("close req", window.on_close_requested(|_| {}).await);
    expect("scale changed", window.on_scale_changed(|_| {}).await);
    expect("theme changed", window.on_theme_changed(|_| {}).await);
    expect("focus changed", window.on_focus_changed(|_| {}).await);
    expect("drag drop", window.on_drag_drop(|_| {}).await);
    let monitor = expect(
        "current monitor",
        crate::api::window::current_monitor().await,
    );
    assert!(monitor.is_some());
    expect("primary", crate::api::window::primary_monitor().await);
    expect(
        "from point",
        crate::api::window::monitor_from_point(0.0, 0.0).await,
    );
    assert_eq!(
        expect("monitors", crate::api::window::available_monitors().await).len(),
        1
    );
    expect("cursor", crate::api::window::cursor_position().await);
    expect("close win", window.close().await);
    expect("destroy", Window::from_label("other").destroy().await);

    let view = expect(
        "webview",
        Webview::create(
            &Window::from_label("main"),
            WebviewOptions::new("view", 0.0, 0.0, 320.0, 240.0),
        )
        .await,
    );
    expect(
        "wv listen",
        view.listen("custom", |_event: event::Event<String>| {})
            .await,
    );
    expect("wv size", view.set_size(LogicalSize::new(10.0, 10.0)).await);
    expect(
        "wv pos",
        view.set_position(LogicalPosition::new(0.0, 0.0)).await,
    );
    expect("wv focus", view.set_focus().await);
    expect("wv autoresize", view.set_auto_resize(true).await);
    expect("wv hide", view.hide().await);
    expect("wv show", view.show().await);
    expect("zoom", view.set_zoom(1.0).await);
    expect("reparent", view.reparent("main").await);
    expect("clear data", Webview::clear_all_browsing_data().await);
    expect("wv color", view.set_background_color(None).await);
    expect("wv drag", view.on_drag_drop(|_| {}).await);
    expect("wv close", view.close().await);

    let wvw = expect(
        "webview window",
        WebviewWindow::create(
            "main",
            WindowOptions::default(),
            WebviewWindowConfig {
                url: Some("index.html".into()),
                ..WebviewWindowConfig::default()
            },
        )
        .await,
    );
    assert_eq!(
        expect("wvw all", WebviewWindow::get_all().await)[0].label,
        "main"
    );
    assert!(expect("wvw label", WebviewWindow::get_by_label("main").await).is_some());
    assert_eq!(wvw.label, "main");

    let item = expect(
        "menu item",
        MenuItem::menu_item(&MenuItemOptions {
            text: "File".into(),
            id: None,
            enabled: Some(true),
            accelerator: None,
        })
        .await,
    );
    let check = expect(
        "check",
        MenuItem::check(&CheckMenuItemOptions {
            text: "Wrap".into(),
            checked: Some(true),
            enabled: None,
            id: None,
            accelerator: None,
        })
        .await,
    );
    let menu = expect(
        "menu",
        MenuItem::menu(&MenuOptions {
            id: Some("app".into()),
            items: None,
        })
        .await,
    );
    expect("submenu", MenuItem::submenu("More", &[item.as_ref()]).await);
    assert_eq!(expect("menu text", item.text().await), "File");
    expect("set text", item.set_text("Open").await);
    assert!(expect("enabled", item.is_enabled().await));
    expect("set enabled", item.set_enabled(true).await);
    expect("accel", item.set_accelerator(Some("CmdOrCtrl+O")).await);
    assert!(expect("checked", check.is_checked().await));
    expect("set checked", check.set_checked(true).await);
    expect("append", menu.append(&item).await);
    expect("prepend", menu.prepend(&item).await);
    expect("insert", menu.insert(&item, 0).await);
    expect("remove item", menu.remove(&item).await);
    expect("popup", menu.popup(Some("main"), Some((1.0, 2.0))).await);
    assert!(expect("app menu", menu.set_as_app_menu().await).is_none());
    assert!(expect("window menu", menu.set_as_window_menu(Some("main")).await).is_none());
    expect("nsapp", menu.set_as_windows_menu_for_nsapp().await);
    expect("help", menu.set_as_help_menu_for_nsapp().await);
    expect("menu icon", item.set_icon(5).await);

    let tray = expect(
        "tray",
        TrayIcon::new(TrayIconOptions {
            tooltip: Some("Demo".into()),
            ..TrayIconOptions::default()
        })
        .await,
    );
    assert!(expect("tray get", TrayIcon::get_by_id("main").await).is_some());
    expect("tray icon", tray.set_icon(Some(5)).await);
    expect("tray template icon", tray.set_icon_templated(Some(5)).await);
    expect(
        "tray icon flag",
        tray.set_icon_with_as_template(Some(5), true).await,
    );
    expect("native icon", tray.set_native_icon("template").await);
    expect("tray menu", tray.set_menu(Some(menu.as_ref())).await);
    expect("tooltip", tray.set_tooltip(Some("Demo")).await);
    expect("tray title", tray.set_title(Some("Demo")).await);
    expect("tray visible", tray.set_visible(true).await);
    expect("temp", tray.set_temp_dir_path(None).await);
    expect("as template", tray.set_icon_as_template(true).await);
    expect("left click", tray.set_show_menu_on_left_click(true).await);
    expect(
        "right click",
        tray.set_show_menu_on_right_click(false).await,
    );
    expect("show menu", tray.show_menu().await);
    expect("remove tray", TrayIcon::remove_by_id("main").await);
    expect("tray close", tray.close().await);
    expect("menu close", menu.close().await);

    expect("autostart?", crate::plugin::autostart::is_enabled().await);
    expect("autostart on", crate::plugin::autostart::enable().await);
    expect("autostart off", crate::plugin::autostart::disable().await);
    expect("vibrate", crate::plugin::haptics::vibrate(20).await);
    expect(
        "impact",
        crate::plugin::haptics::impact_feedback("medium").await,
    );
    expect(
        "notify haptic",
        crate::plugin::haptics::notification_feedback("success").await,
    );
    expect(
        "selection",
        crate::plugin::haptics::selection_feedback().await,
    );
    expect("matches", crate::plugin::cli::get_matches().await);
    expect("bio status", crate::plugin::biometric::check_status().await);
    expect(
        "bio auth",
        crate::plugin::biometric::authenticate("unlock", None).await,
    );
    expect(
        "cipher",
        crate::plugin::biometric::biometric_cipher("unlock", None).await,
    );
    expect(
        "scan code",
        crate::plugin::barcode_scanner::scan(None).await,
    );
    expect(
        "cancel scan",
        crate::plugin::barcode_scanner::cancel().await,
    );
    expect(
        "scan perm",
        crate::plugin::barcode_scanner::check_permissions().await,
    );
    expect(
        "scan ask",
        crate::plugin::barcode_scanner::request_permissions().await,
    );
    expect(
        "scan settings",
        crate::plugin::barcode_scanner::open_app_settings().await,
    );
    expect(
        "clip write",
        crate::plugin::clipboard_manager::write_text("clip", None).await,
    );
    assert_eq!(
        expect(
            "clip read",
            crate::plugin::clipboard_manager::read_text().await
        ),
        "clip"
    );
    expect(
        "clip image",
        crate::plugin::clipboard_manager::write_image(5).await,
    );
    expect(
        "clip image read",
        crate::plugin::clipboard_manager::read_image().await,
    );
    expect(
        "clip html",
        crate::plugin::clipboard_manager::write_html("<b>hi</b>", Some("hi")).await,
    );
    expect(
        "clip clear",
        crate::plugin::clipboard_manager::clear().await,
    );
    expect(
        "secret",
        crate::plugin::clipboard_manager::write_secret("token").await,
    );
    expect("links", crate::plugin::deep_link::get_current().await);
    expect(
        "register link",
        crate::plugin::deep_link::register("demo").await,
    );
    assert!(expect(
        "link?",
        crate::plugin::deep_link::is_registered("demo").await
    ));
    expect("unlink", crate::plugin::deep_link::unregister("demo").await);
    expect(
        "open url event",
        crate::plugin::deep_link::on_open_url(|_| {}).await,
    );
    expect(
        "shortcut",
        crate::plugin::global_shortcut::register(&["CmdOrCtrl+K"], |_| {}).await,
    );
    assert!(expect(
        "shortcut?",
        crate::plugin::global_shortcut::is_registered("CmdOrCtrl+K").await
    ));
    expect(
        "unshortcut",
        crate::plugin::global_shortcut::unregister(&["CmdOrCtrl+K"]).await,
    );
    expect(
        "unshortcut all",
        crate::plugin::global_shortcut::unregister_all().await,
    );
    expect(
        "move",
        crate::plugin::positioner::move_window(crate::plugin::positioner::Position::TopRight).await,
    );
    expect(
        "move constrained",
        crate::plugin::positioner::move_window_constrained(
            crate::plugin::positioner::Position::Center,
        )
        .await,
    );
    expect(
        "tray state",
        crate::plugin::positioner::set_tray_icon_state(&json!({ "x": 0 }), &json!({ "width": 16 }))
            .await,
    );
    expect(
        "save state",
        crate::plugin::window_state::save_window_state(&json!(["size"])).await,
    );
    expect(
        "restore",
        crate::plugin::window_state::restore_state("main", &json!(["size"])).await,
    );
    expect(
        "restore current",
        crate::plugin::window_state::restore_state_current(&json!(["position"])).await,
    );
    assert_eq!(
        expect("state file", crate::plugin::window_state::filename().await),
        ".window-state.json"
    );
    expect("process exit", crate::plugin::process::exit(0).await);
    expect("relaunch", crate::plugin::process::relaunch().await);
    expect(
        "open url",
        crate::plugin::opener::open_url("https://example.test", None).await,
    );
    expect(
        "open path",
        crate::plugin::opener::open_path("/tmp/notes.txt", None).await,
    );
    expect(
        "reveal",
        crate::plugin::opener::reveal_item_in_dir(&["/tmp/notes.txt"]).await,
    );
    assert_eq!(
        expect("locale", crate::plugin::os::locale().await).as_deref(),
        Some("en-US")
    );
    assert_eq!(expect("host", crate::plugin::os::hostname().await), "ci");
    assert_eq!(crate::plugin::os::platform().unwrap(), "linux");
    assert_eq!(crate::plugin::os::family().unwrap(), "unix");
    assert_eq!(crate::plugin::os::arch().unwrap(), "x86_64");
    assert_eq!(crate::plugin::os::os_type().unwrap(), "Linux");
    assert_eq!(crate::plugin::os::version().unwrap(), "6.8.0");
    assert_eq!(crate::plugin::os::eol().unwrap(), "\n");
    assert_eq!(crate::plugin::os::exe_extension().unwrap(), "");
    let log_options = crate::plugin::log::LogOptions::default();
    expect("log", crate::plugin::log::info("hello", &log_options).await);
    expect(
        "warn",
        crate::plugin::log::warn("careful", &log_options).await,
    );
    expect(
        "error",
        crate::plugin::log::error("boom", &log_options).await,
    );
    expect(
        "debug",
        crate::plugin::log::debug("step", &log_options).await,
    );
    expect(
        "trace",
        crate::plugin::log::trace("tick", &log_options).await,
    );
    expect("logger", crate::plugin::log::attach_logger(|_| {}).await);

    let opened = expect(
        "dialog",
        dialog::open(&OpenDialogOptions {
            title: Some("Open".into()),
            ..OpenDialogOptions::default()
        })
        .await,
    );
    assert!(opened.is_some());
    expect(
        "save dialog",
        dialog::save(&SaveDialogOptions::default()).await,
    );
    let answer = expect(
        "message",
        dialog::message(
            "Save changes",
            &MessageOptions {
                title: Some("Demo".into()),
                kind: Some("info".into()),
                buttons: Some(MessageButtons::ok()),
            },
        )
        .await,
    );
    assert_eq!(answer, "Ok");
    assert!(expect(
        "ask",
        dialog::ask("Continue?", None, None, None, None).await
    ));
    assert!(expect(
        "confirm",
        dialog::confirm("Ship it?", None, None, None, None).await
    ));

    let file = expect(
        "open file",
        fs::open(
            "notes.txt",
            Some(&OpenOptions {
                read: Some(true),
                base_dir: Some(BaseDirectory::AppData),
                ..OpenOptions::default()
            }),
        )
        .await,
    );
    let created = expect("create file", fs::create("notes.txt", None).await);
    assert_eq!(expect("read", file.read(8).await).unwrap(), b"hi");
    expect("seek", file.seek(0, SeekMode::Start).await);
    expect("fstat", file.stat().await);
    expect("ftruncate", file.truncate(Some(2)).await);
    expect("fwrite", file.write(b"hi").await);
    expect("fclose", file.close().await);
    expect("cclose", created.close().await);
    expect("copy", fs::copy_file("a", "b", None, None).await);
    expect(
        "mkdir",
        fs::mkdir("logs", true, Some(BaseDirectory::AppLog)).await,
    );
    assert_eq!(expect("readdir", fs::read_dir(".", None).await).len(), 1);
    assert_eq!(
        expect("read file", fs::read_file("notes.txt", None).await),
        b"hello"
    );
    assert_eq!(
        expect("read text", fs::read_text_file("notes.txt", None).await),
        "hello"
    );
    expect("lines", fs::read_text_file_lines("notes.txt", None).await);
    expect("remove", fs::remove("notes.txt", false, None).await);
    expect("rename", fs::rename("a", "b", None, None).await);
    expect("stat", fs::stat("notes.txt", None).await);
    expect("lstat", fs::lstat("notes.txt", None).await);
    expect("truncate", fs::truncate("notes.txt", 0, None).await);
    expect(
        "write file",
        fs::write_file("notes.txt", b"hello", None).await,
    );
    expect(
        "write text",
        fs::write_text_file("notes.txt", "hello", None).await,
    );
    assert!(expect("exists", fs::exists("notes.txt", None).await));
    expect("size", fs::size("notes.txt", None).await);
    let watcher = expect(
        "watch",
        fs::watch(&["."], &WatchOptions::default(), |_| {}).await,
    );
    expect("unwatch", watcher.close().await);
    expect(
        "start scope",
        fs::start_accessing_security_scoped_resource("/tmp").await,
    );
    expect(
        "stop scope",
        fs::stop_accessing_security_scoped_resource("/tmp").await,
    );

    let here = expect(
        "geo",
        geolocation::get_current_position(Some(&PositionOptions {
            enable_high_accuracy: true,
            timeout: 1000,
            maximum_age: 0,
        }))
        .await,
    );
    assert_eq!(here.coords.latitude, 52.5);
    let watch = expect(
        "watch geo",
        geolocation::watch_position(
            &PositionOptions {
                enable_high_accuracy: false,
                timeout: 1000,
                maximum_age: 0,
            },
            |_| {},
            |_| {},
        )
        .await,
    );
    expect("clear watch", watch.clear().await);
    expect("geo perm", geolocation::check_permissions().await);
    expect(
        "geo ask",
        geolocation::request_permissions(Some(&["location"])).await,
    );

    let response = expect(
        "fetch",
        http::fetch(&Request::get("https://example.test/hi")).await,
    );
    assert_eq!(response.status, 200);
    assert_eq!(expect("body", response.text().await), "hi");
    expect("cancel body", response.cancel().await);

    let output = expect("exec", Command::new("echo", ["ok"]).execute().await);
    assert_eq!(output.code, Some(0));
    let child = expect(
        "spawn",
        Command::sidecar("bin", ["--flag"]).spawn(|_| {}).await,
    );
    expect("stdin", child.write(&"hi").await);
    expect("kill", child.kill().await);
    expect("shell open", shell::open("/tmp", Some("xdg-open")).await);

    let db = expect("sql", Database::load("sqlite:demo.db", None).await);
    let query = expect(
        "exec sql",
        db.execute("insert into t values (?)", &[json!(1)]).await,
    );
    assert_eq!(query.rows_affected, 1);
    let rows: Vec<Value> = expect("select", db.select("select 1 as n", &[]).await);
    assert_eq!(rows.len(), 1);
    assert!(expect("sql close", db.close().await));

    let store = expect("store", Store::load("settings.json", None).await);
    expect("get store", store::get_store("settings.json").await);
    expect("set", store.set("token", &"stored").await);
    assert_eq!(
        expect("get", store.get::<String>("token").await).as_deref(),
        Some("stored")
    );
    assert!(expect("has", store.has("token").await));
    expect("keys", store.keys().await);
    let values: Vec<String> = expect("values", store.values().await);
    assert_eq!(values, ["stored"]);
    let entries: Vec<(String, String)> = expect("entries", store.entries().await);
    assert_eq!(entries.len(), 1);
    assert_eq!(expect("len", store.length().await), 1);
    expect("reload", store.reload(None).await);
    expect("save store", store.save().await);
    expect("reset", store.reset().await);
    assert!(expect("delete", store.delete("token").await));
    expect("clear store", store.clear().await);
    expect("on change", store.on_change::<String, _>(|_, _| {}).await);
    expect("store close", store.close().await);

    let mut update = expect(
        "check",
        updater::check(Some(&CheckOptions::default())).await,
    )
    .unwrap();
    assert_eq!(update.version, "0.2.0");
    expect("download", update.download(None, |_| {}).await);
    expect("install", update.install(None).await);
    expect(
        "download install",
        update.download_and_install(None, None, |_| {}).await,
    );
    expect("update close", update.close().await);

    expect(
        "upload",
        upload::upload(
            "https://example.test",
            "notes.txt",
            &[],
            HttpMethod::Put,
            |_| {},
        )
        .await,
    );
    expect(
        "download file",
        upload::download("https://example.test/a", "a.bin", &[], None, |_| {}).await,
    );

    let socket = expect(
        "ws",
        crate::plugin::websocket::WebSocket::connect("wss://example.test", None, |_| {}).await,
    );
    expect("ws text", socket.send_text("ping").await);
    expect("ws bin", socket.send(&Message::binary(vec![1, 2])).await);
    expect("ws bye", socket.disconnect().await);

    assert!(expect("nfc?", nfc::is_available().await));
    expect(
        "nfc scan",
        nfc::scan(&ScanKind::Tag(Default::default()), &ScanOptions::default()).await,
    );
    expect(
        "nfc write",
        nfc::write(
            &[Record {
                format: TypeNameFormat::NfcWellKnown,
                kind: nfc::RTD_TEXT.to_vec(),
                id: vec![],
                payload: b"hi".to_vec(),
            }],
            None,
        )
        .await,
    );

    assert!(expect(
        "granted",
        notification::is_permission_granted().await
    ));
    assert_eq!(
        expect("ask notify", notification::request_permission().await),
        "granted"
    );
    expect(
        "notify",
        notification::send(&NotificationOptions::new("Hello")).await,
    );
    expect(
        "actions",
        notification::register_action_types(&[ActionType {
            id: "reply".into(),
            actions: vec![Action {
                id: "yes".into(),
                title: "Yes".into(),
                requires_authentication: None,
                foreground: None,
                destructive: None,
                input: None,
                input_button_title: None,
                input_placeholder: None,
            }],
        }])
        .await,
    );
    expect("pending", notification::pending().await);
    expect("cancel ids", notification::cancel(&[1]).await);
    expect("cancel all", notification::cancel_all().await);
    expect("active", notification::active().await);
    expect(
        "remove active",
        notification::remove_active(&[json!({ "id": 1 })]).await,
    );
    expect("remove all", notification::remove_all_active().await);
    expect(
        "channel",
        notification::create_channel(&NotifyChannel {
            id: "default".into(),
            name: "Default".into(),
            description: None,
            sound: None,
            lights: None,
            light_color: None,
            vibration: None,
            importance: None,
            visibility: None,
        })
        .await,
    );
    expect(
        "drop channel",
        notification::remove_channel("default").await,
    );
    expect("channels", notification::channels().await);
    expect("on notify", notification::on_notification(|_| {}).await);
    expect("on action", notification::on_action(|_| {}).await);

    let hold = expect(
        "stronghold",
        stronghold::Stronghold::load("vault.hold", "password").await,
    );
    let client = expect("client", hold.create_client("app").await);
    expect("load client", hold.load_client("app").await);
    expect("hold save", hold.save().await);
    let records = client.store();
    expect("record", records.get("token").await);
    expect(
        "insert record",
        records.insert("token", b"stored", None).await,
    );
    expect("remove record", records.remove("token").await);
    let vault = client.vault("secrets");
    expect("put secret", vault.insert("seed", b"abc").await);
    expect("drop secret", vault.remove("seed").await);
    let loc = Location::generic("secrets", "seed");
    expect("slip10", vault.generate_slip10_seed(&loc, Some(32)).await);
    expect(
        "derive",
        vault
            .derive_slip10(&[0], "Seed", &loc, &Location::counter("secrets", 0))
            .await,
    );
    expect("sign", vault.sign_ed25519(&loc, "hello").await);
    expect("unload", hold.unload().await);

    let required = [
        "plugin:app|name",
        "plugin:app|version",
        "plugin:app|exit",
        "plugin:event|listen",
        "plugin:event|emit",
        "plugin:event|emit_to",
        "plugin:path|resolve_directory",
        "plugin:path|join",
        "plugin:image|new",
        "plugin:window|create",
        "plugin:window|scale_factor",
        "plugin:window|set_title",
        "plugin:window|available_monitors",
        "plugin:webview|create_webview",
        "plugin:webview|create_webview_window",
        "plugin:webview|clear_all_browsing_data",
        "plugin:menu|new",
        "plugin:menu|popup",
        "plugin:menu|set_as_app_menu",
        "plugin:tray|new",
        "plugin:tray|set_tooltip",
        "plugin:autostart|enable",
        "plugin:haptics|vibrate",
        "plugin:cli|cli_matches",
        "plugin:biometric|authenticate",
        "plugin:barcode-scanner|scan",
        "plugin:clipboard-manager|read_text",
        "plugin:deep-link|register",
        "plugin:global-shortcut|register",
        "plugin:positioner|move_window",
        "plugin:window-state|save_window_state",
        "plugin:process|restart",
        "plugin:opener|open_url",
        "plugin:os|hostname",
        "plugin:log|log",
        "plugin:dialog|open",
        "plugin:dialog|message",
        "plugin:fs|read",
        "plugin:fs|read_text_file",
        "plugin:fs|write_file",
        "plugin:fs|watch",
        "plugin:geolocation|get_current_position",
        "plugin:http|fetch",
        "plugin:http|fetch_send",
        "plugin:http|fetch_read_body",
        "plugin:shell|execute",
        "plugin:shell|spawn",
        "plugin:sql|select",
        "plugin:store|set",
        "plugin:store|get",
        "plugin:updater|check",
        "plugin:updater|download",
        "plugin:upload|upload",
        "plugin:websocket|connect",
        "plugin:nfc|scan",
        "plugin:notification|notify",
        "plugin:stronghold|initialize",
        "plugin:stronghold|execute_procedure",
        "plugin:resources|close",
    ];
    for cmd in required {
        require(cmd);
    }
    assert!(args_of("plugin:fs|read_text_file").contains("notes.txt"));
    assert!(args_of("plugin:dialog|message").contains("Save changes"));
    assert!(
        calls().len() > 200,
        "expected a broad command trace, got {}",
        calls().len()
    );
}
