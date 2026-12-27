//! One call per module. The button in the Sycamore window runs these.

use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;

use tauri_wasm_rs::api::event::{self, Event};
use tauri_wasm_rs::api::image::Image;
use tauri_wasm_rs::api::menu::{MenuItem, MenuItemOptions};
use tauri_wasm_rs::api::path;
use tauri_wasm_rs::api::tray::{TrayIcon, TrayIconOptions};
use tauri_wasm_rs::api::webview::Webview;
use tauri_wasm_rs::api::window::Window;
use tauri_wasm_rs::plugin::fs::{self, WriteFileOptions};
use tauri_wasm_rs::plugin::http::{self, Request};
use tauri_wasm_rs::plugin::log::{self, LogLevel, LogOptions};
use tauri_wasm_rs::plugin::notification::{self, NotificationOptions};
use tauri_wasm_rs::plugin::positioner::{self, Position};
use tauri_wasm_rs::plugin::shell::Command;
use tauri_wasm_rs::plugin::sql::{Database, LoadOptions};
use tauri_wasm_rs::plugin::store;
use tauri_wasm_rs::plugin::stronghold::Stronghold;
use tauri_wasm_rs::plugin::upload::{self, HttpMethod};
use tauri_wasm_rs::plugin::websocket::{self, ConnectionConfig};
use tauri_wasm_rs::{BaseDirectory, Error, convert_file_src, is_tauri};

#[derive(Clone, Copy)]
pub struct Probe {
    pub name: &'static str,
    pub devices: &'static str,
    pub note: &'static str,
    pub call: fn() -> Pin<Box<dyn Future<Output = String>>>,
}

const ALL: &str = "Linux · macOS · Windows · Android · iOS";
const DESKTOP: &str = "Linux · macOS · Windows";
const MOBILE: &str = "Android · iOS";
const BIOMETRIC: &str = "macOS · Android · iOS";

fn pin(future: impl Future<Output = String> + 'static) -> Pin<Box<dyn Future<Output = String>>> {
    Box::pin(future)
}

fn show<T: std::fmt::Display>(result: Result<T, Error>) -> String {
    match result {
        Ok(value) => value.to_string(),
        Err(err) => format!("error: {err}"),
    }
}

pub fn all() -> &'static [Probe] {
    &PROBES
}

/// Calls that open a dialog, launch a browser, move the window, or quit.
pub fn is_safe(name: &str) -> bool {
    !matches!(name, "dialog" | "opener" | "positioner" | "process")
}

static PROBES: [Probe; 39] = [
    Probe {
        name: "app",
        devices: ALL,
        note: "Name, version, identifier.",
        call: || pin(app()),
    },
    Probe {
        name: "path",
        devices: ALL,
        note: "Separator and the app data directory.",
        call: || pin(path_probe()),
    },
    Probe {
        name: "event",
        devices: ALL,
        note: "Listen, then emit.",
        call: || pin(event_probe()),
    },
    Probe {
        name: "os",
        devices: ALL,
        note: "Platform and hostname.",
        call: || pin(os_probe()),
    },
    Probe {
        name: "image",
        devices: ALL,
        note: "A 1×1 image in the resource table.",
        call: || pin(image_probe()),
    },
    Probe {
        name: "dpi",
        devices: DESKTOP,
        note: "Converts a logical window size at scale 2. No IPC.",
        call: || pin(dpi_probe()),
    },
    Probe {
        name: "window",
        devices: DESKTOP,
        note: "Scale factor and a new title.",
        call: || pin(window_probe()),
    },
    Probe {
        name: "webview",
        devices: DESKTOP,
        note: "The webview this page is running in.",
        call: || pin(webview_probe()),
    },
    Probe {
        name: "webview-window",
        devices: DESKTOP,
        note: "The same window, as a WebviewWindow.",
        call: || pin(webview_window_probe()),
    },
    Probe {
        name: "menu",
        devices: DESKTOP,
        note: "Creates a menu item. Does not open it.",
        call: || pin(menu_probe()),
    },
    Probe {
        name: "tray",
        devices: DESKTOP,
        note: "Adds a tray icon. Needs a desktop session.",
        call: || pin(tray_probe()),
    },
    Probe {
        name: "fs",
        devices: ALL,
        note: "Writes and reads a file in app data.",
        call: || pin(fs_probe()),
    },
    Probe {
        name: "store",
        devices: ALL,
        note: "Sets a key and reads it back.",
        call: || pin(store_probe()),
    },
    Probe {
        name: "http",
        devices: ALL,
        note: "GET http://127.0.0.1:17321/health",
        call: || pin(http_probe()),
    },
    Probe {
        name: "shell",
        devices: DESKTOP,
        note: "Runs echo. The example scopes /usr/bin/echo.",
        call: || pin(shell_probe()),
    },
    Probe {
        name: "sql",
        devices: ALL,
        note: "Creates a sqlite table and reads a row.",
        call: || pin(sql_probe()),
    },
    Probe {
        name: "log",
        devices: ALL,
        note: "Forwards one info line to the log plugin.",
        call: || pin(log_probe()),
    },
    Probe {
        name: "clipboard",
        devices: ALL,
        note: "Writes text, then reads it.",
        call: || pin(clipboard_probe()),
    },
    Probe {
        name: "notification",
        devices: ALL,
        note: "Checks permission, then sends one notification.",
        call: || pin(notification_probe()),
    },
    Probe {
        name: "dialog",
        devices: ALL,
        note: "Opens a message dialog and waits for you.",
        call: || pin(dialog_probe()),
    },
    Probe {
        name: "opener",
        devices: ALL,
        note: "Opens https://example.com in the system browser.",
        call: || pin(opener_probe()),
    },
    Probe {
        name: "websocket",
        devices: ALL,
        note: "Connects to ws://127.0.0.1:17321/ws",
        call: || pin(websocket_probe()),
    },
    Probe {
        name: "upload",
        devices: ALL,
        note: "Uploads a file to the local server.",
        call: || pin(upload_probe()),
    },
    Probe {
        name: "stronghold",
        devices: ALL,
        note: "Writes one encrypted record.",
        call: || pin(stronghold_probe()),
    },
    Probe {
        name: "autostart",
        devices: DESKTOP,
        note: "Reports whether launch-at-login is on. Does not enable it.",
        call: || pin(autostart_probe()),
    },
    Probe {
        name: "global-shortcut",
        devices: DESKTOP,
        note: "Asks if a shortcut is registered.",
        call: || pin(shortcut_probe()),
    },
    Probe {
        name: "deep-link",
        devices: ALL,
        note: "Current launch URLs, if any.",
        call: || pin(deep_link_probe()),
    },
    Probe {
        name: "cli",
        devices: DESKTOP,
        note: "Parsed process arguments.",
        call: || pin(cli_probe()),
    },
    Probe {
        name: "positioner",
        devices: DESKTOP,
        note: "Moves this window to the center of the screen.",
        call: || pin(positioner_probe()),
    },
    Probe {
        name: "window-state",
        devices: DESKTOP,
        note: "The file the plugin saves window geometry to.",
        call: || pin(window_state_probe()),
    },
    Probe {
        name: "updater",
        devices: DESKTOP,
        note: "Checks the local endpoint. It is not a signed release.",
        call: || pin(updater_probe()),
    },
    Probe {
        name: "geolocation",
        devices: ALL,
        note: "Permission state. Does not wait for a GPS fix.",
        call: || pin(geolocation_probe()),
    },
    Probe {
        name: "biometric",
        devices: BIOMETRIC,
        note: "Status only. Does not prompt.",
        call: || pin(biometric_probe()),
    },
    Probe {
        name: "haptics",
        devices: MOBILE,
        note: "Selection feedback. Desktop returns ok and does nothing.",
        call: || pin(haptics_probe()),
    },
    Probe {
        name: "barcode-scanner",
        devices: MOBILE,
        note: "Permission check. The desktop build has no scanner plugin.",
        call: || pin(barcode_probe()),
    },
    Probe {
        name: "nfc",
        devices: MOBILE,
        note: "Availability. Desktop has no NFC plugin.",
        call: || pin(nfc_probe()),
    },
    Probe {
        name: "process",
        devices: ALL,
        note: "exit and relaunch quit the app. This button does not call them.",
        call: || pin(process_probe()),
    },
    Probe {
        name: "core",
        devices: ALL,
        note: "convertFileSrc, then a raw plugin:app|name invoke.",
        call: || pin(core_probe()),
    },
    Probe {
        name: "console",
        devices: ALL,
        note: "One info line on the webview console. Not a Tauri command.",
        call: || pin(console_probe()),
    },
];

async fn app() -> String {
    if !is_tauri() {
        return "not inside Tauri".into();
    }
    let name = show(tauri_wasm_rs::api::app::get_name().await);
    let version = show(tauri_wasm_rs::api::app::get_version().await);
    let id = show(tauri_wasm_rs::api::app::get_identifier().await);
    format!("{name}\n{version}\n{id}")
}

async fn path_probe() -> String {
    let sep = show(path::sep().map_err(Error::from));
    let data = show(path::app_data_dir().await);
    format!("sep {sep}\n{data}")
}

async fn event_probe() -> String {
    let seen = Rc::new(Cell::new(false));
    let flag = seen.clone();
    let unlisten = match event::listen("example", move |event: Event<String>| {
        if event.payload == "ping" {
            flag.set(true);
        }
    })
    .await
    {
        Ok(unlisten) => unlisten,
        Err(err) => return format!("error: {err}"),
    };
    if let Err(err) = event::emit("example", &"ping").await {
        return format!("error: {err}");
    }
    for _ in 0..20 {
        if seen.get() {
            drop(unlisten);
            return "heard ping".into();
        }
        sleep(25).await;
    }
    drop(unlisten);
    "event did not arrive".into()
}

async fn os_probe() -> String {
    let platform = show(tauri_wasm_rs::plugin::os::platform().map_err(Error::from));
    let host = show(tauri_wasm_rs::plugin::os::hostname().await);
    format!("{platform}\n{host}")
}

async fn image_probe() -> String {
    match Image::new(&[255, 0, 0, 255], 1, 1).await {
        Ok(image) => show(
            image
                .size()
                .await
                .map(|size| format!("{}×{}", size.width, size.height)),
        ),
        Err(err) => format!("error: {err}"),
    }
}

async fn window_probe() -> String {
    let window = match Window::get_current() {
        Ok(window) => window,
        Err(err) => return format!("error: {err}"),
    };
    let scale = show(window.scale_factor().await);
    if let Err(err) = window.set_title("tauri-wasm example").await {
        return format!("error: {err}");
    }
    let title = show(window.title().await);
    format!("scale {scale}\n{title}")
}

async fn webview_probe() -> String {
    match Webview::get_current() {
        Ok(webview) => format!("{} / {}", webview.label, webview.window_label),
        Err(err) => format!("error: {err}"),
    }
}

async fn menu_probe() -> String {
    match MenuItem::menu_item(&MenuItemOptions {
        text: "Example".into(),
        id: None,
        enabled: Some(true),
        accelerator: None,
    })
    .await
    {
        Ok(item) => show(item.text().await),
        Err(err) => format!("error: {err}"),
    }
}

async fn tray_probe() -> String {
    let mut options = TrayIconOptions::default();
    options.tooltip = Some("tauri-wasm".into());
    match TrayIcon::new(options).await {
        Ok(icon) => format!("id {}", icon.id),
        Err(err) => format!("error: {err}"),
    }
}

async fn fs_probe() -> String {
    if let Err(err) = fs::mkdir("example", true, Some(BaseDirectory::AppData)).await {
        return format!("error: {err}");
    }
    let options = WriteFileOptions {
        create: Some(true),
        base_dir: Some(BaseDirectory::AppData),
        ..WriteFileOptions::default()
    };
    if let Err(err) = fs::write_text_file("example/note.txt", "hello", Some(&options)).await {
        return format!("error: {err}");
    }
    show(fs::read_text_file("example/note.txt", Some(BaseDirectory::AppData)).await)
}

async fn store_probe() -> String {
    let stored = match store::load("example.json", None).await {
        Ok(stored) => stored,
        Err(err) => return format!("error: {err}"),
    };
    if let Err(err) = stored.set("token", &"stored").await {
        return format!("error: {err}");
    }
    match stored.get::<String>("token").await {
        Ok(value) => format!("{value:?}"),
        Err(err) => format!("error: {err}"),
    }
}

async fn http_probe() -> String {
    let response = match http::fetch(&Request::get("http://127.0.0.1:17321/health")).await {
        Ok(response) => response,
        Err(err) => return format!("error: {err}"),
    };
    let body = show(response.text().await);
    format!("{} {body}", response.status)
}

async fn shell_probe() -> String {
    match Command::new("echo", ["tauri-wasm"]).execute().await {
        Ok(output) => output.stdout.to_string(),
        Err(err) => format!("error: {err}"),
    }
}

async fn sql_probe() -> String {
    let db = match Database::load(
        "sqlite:example.db",
        Some(&LoadOptions {
            auto_create: Some(true),
        }),
    )
    .await
    {
        Ok(db) => db,
        Err(err) => return format!("error: {err}"),
    };
    if let Err(err) = db
        .execute("create table if not exists items (n integer)", &[])
        .await
    {
        return format!("error: {err}");
    }
    if let Err(err) = db.execute("insert into items (n) values (7)", &[]).await {
        return format!("error: {err}");
    }
    match db
        .select::<Vec<serde_json::Value>>("select n from items order by n desc limit 1", &[])
        .await
    {
        Ok(rows) => format!("{rows:?}"),
        Err(err) => format!("error: {err}"),
    }
}

async fn log_probe() -> String {
    show(
        log::log(LogLevel::Info, "example", &LogOptions::default())
            .await
            .map(|()| "logged"),
    )
}

async fn clipboard_probe() -> String {
    if let Err(err) = tauri_wasm_rs::plugin::clipboard_manager::write_text("tauri-wasm", None).await
    {
        return format!("error: {err}");
    }
    show(tauri_wasm_rs::plugin::clipboard_manager::read_text().await)
}

async fn notification_probe() -> String {
    let granted = show(notification::is_permission_granted().await);
    let mut options = NotificationOptions::new("tauri-wasm");
    options.body = Some("Sent from the Sycamore example.".into());
    let sent = show(notification::send(&options).await.map(|()| "sent"));
    format!("granted {granted}\n{sent}")
}

async fn dialog_probe() -> String {
    show(
        tauri_wasm_rs::plugin::dialog::message(
            "This is the dialog plugin.",
            &tauri_wasm_rs::plugin::dialog::MessageOptions::default(),
        )
        .await,
    )
}

async fn opener_probe() -> String {
    show(
        tauri_wasm_rs::plugin::opener::open_url("https://example.com", None)
            .await
            .map(|()| "opened"),
    )
}

async fn websocket_probe() -> String {
    match websocket::WebSocket::connect(
        "ws://127.0.0.1:17321/ws",
        None::<&ConnectionConfig>,
        |_| {},
    )
    .await
    {
        Ok(socket) => format!("id {}", socket.id()),
        Err(err) => format!("error: {err}"),
    }
}

async fn upload_probe() -> String {
    let options = WriteFileOptions {
        create: Some(true),
        base_dir: Some(BaseDirectory::AppData),
        ..WriteFileOptions::default()
    };
    if let Err(err) = fs::mkdir("example", true, Some(BaseDirectory::AppData)).await {
        return format!("error: {err}");
    }
    if let Err(err) = fs::write_text_file("example/upload.txt", "body", Some(&options)).await {
        return format!("error: {err}");
    }
    let dir = match path::app_data_dir().await {
        Ok(dir) => dir,
        Err(err) => return format!("error: {err}"),
    };
    show(
        upload::upload(
            "http://127.0.0.1:17321/upload",
            &format!("{dir}/example/upload.txt"),
            &[],
            HttpMethod::Post,
            |_| {},
        )
        .await,
    )
}

async fn stronghold_probe() -> String {
    let hold = match Stronghold::load("example.stronghold", "example-password").await {
        Ok(hold) => hold,
        Err(err) => return format!("error: {err}"),
    };
    let client = match hold.create_client("example").await {
        Ok(client) => client,
        Err(err) => return format!("error: {err}"),
    };
    if let Err(err) = client.store().insert("k", b"v", None).await {
        return format!("error: {err}");
    }
    let value = show(
        client
            .store()
            .get("k")
            .await
            .map(|value| format!("{value:?}")),
    );
    let _ = hold.save().await;
    value
}

async fn autostart_probe() -> String {
    show(
        tauri_wasm_rs::plugin::autostart::is_enabled()
            .await
            .map(|on| format!("enabled {on}")),
    )
}

async fn shortcut_probe() -> String {
    show(
        tauri_wasm_rs::plugin::global_shortcut::is_registered("CommandOrControl+Shift+E")
            .await
            .map(|on| format!("registered {on}")),
    )
}

async fn deep_link_probe() -> String {
    show(
        tauri_wasm_rs::plugin::deep_link::get_current()
            .await
            .map(|urls| format!("{urls:?}")),
    )
}

async fn cli_probe() -> String {
    show(
        tauri_wasm_rs::plugin::cli::get_matches()
            .await
            .map(|value| value.to_string()),
    )
}

async fn positioner_probe() -> String {
    show(
        positioner::move_window(Position::Center)
            .await
            .map(|()| "centered"),
    )
}

async fn window_state_probe() -> String {
    show(tauri_wasm_rs::plugin::window_state::filename().await)
}

async fn updater_probe() -> String {
    match tauri_wasm_rs::plugin::updater::check(None).await {
        Ok(Some(update)) => format!("update {}", update.version),
        Ok(None) => "no update".into(),
        Err(err) => format!("error: {err}"),
    }
}

async fn geolocation_probe() -> String {
    show(
        tauri_wasm_rs::plugin::geolocation::check_permissions()
            .await
            .map(|status| format!("{status:?}")),
    )
}

async fn biometric_probe() -> String {
    show(
        tauri_wasm_rs::plugin::biometric::check_status()
            .await
            .map(|value| value.to_string()),
    )
}

async fn haptics_probe() -> String {
    show(
        tauri_wasm_rs::plugin::haptics::selection_feedback()
            .await
            .map(|value| value.to_string()),
    )
}

async fn barcode_probe() -> String {
    show(
        tauri_wasm_rs::plugin::barcode_scanner::check_permissions()
            .await
            .map(|value| value.to_string()),
    )
}

async fn nfc_probe() -> String {
    show(
        tauri_wasm_rs::plugin::nfc::is_available()
            .await
            .map(|on| format!("available {on}")),
    )
}

async fn process_probe() -> String {
    "exit and relaunch are wired, but this button does not call them".into()
}

async fn dpi_probe() -> String {
    let size = tauri_wasm_rs::api::dpi::LogicalSize::new(1100.0, 760.0)
        .to_physical(2.0)
        .round();
    format!("1100×760 @2 → {}×{}", size.width, size.height)
}

async fn webview_window_probe() -> String {
    match tauri_wasm_rs::api::webview_window::WebviewWindow::get_current() {
        Ok(window) => format!("{}", window.label),
        Err(err) => format!("error: {err}"),
    }
}

async fn console_probe() -> String {
    tauri_wasm_rs::js::console::info("tauri-wasm example");
    "wrote one info line to the webview console".into()
}

async fn core_probe() -> String {
    let src = show(convert_file_src("/tmp/tauri-wasm.txt", None));
    let name = show(
        tauri_wasm_rs::api::core::invoke::<String, _>("plugin:app|name", &serde_json::json!({}))
            .await,
    );
    format!("convertFileSrc {src}\ninvoke {name}")
}

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let global = js_sys::global();
        let set_timeout = js_sys::Reflect::get(&global, &"setTimeout".into()).unwrap_or_default();
        if let Ok(set_timeout) = set_timeout.dyn_into::<js_sys::Function>() {
            let _ = set_timeout.call2(&global, &resolve, &JsValue::from_f64(ms as f64));
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}
