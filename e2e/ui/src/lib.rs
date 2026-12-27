//! Runs inside the real Tauri webview. Every call goes through `__TAURI_INTERNALS__`.

use std::cell::Cell;
use std::rc::Rc;

use serde::Serialize;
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
use tauri_wasm_rs::plugin::positioner::{self, Position};
use tauri_wasm_rs::plugin::shell::Command;
use tauri_wasm_rs::plugin::sql::{Database, LoadOptions};
use tauri_wasm_rs::plugin::store;
use tauri_wasm_rs::plugin::stronghold::Stronghold;
use tauri_wasm_rs::plugin::upload::{self, HttpMethod};
use tauri_wasm_rs::plugin::websocket::{self, ConnectionConfig};
use tauri_wasm_rs::{BaseDirectory, Error, convert_file_src, is_tauri};
use wasm_bindgen::prelude::*;

const HOST: &str = "http://127.0.0.1:17321";

struct Report {
    lines: Vec<String>,
    failed: bool,
}

impl Report {
    fn push(&mut self, hard: bool, name: &str, result: Result<(), String>) {
        match result {
            Ok(()) => self.lines.push(format!("ok   {name}")),
            Err(err) if hard => {
                self.failed = true;
                self.lines.push(format!("FAIL {name}: {err}"));
            }
            Err(err) => self.lines.push(format!("soft {name}: {err}")),
        }
    }
}

fn show(err: Error) -> String {
    err.to_string()
}

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let global = js_sys::global();
        let set_timeout = js_sys::Reflect::get(&global, &JsValue::from_str("setTimeout"))
            .unwrap_or(JsValue::UNDEFINED);
        if let Ok(set_timeout) = set_timeout.dyn_into::<js_sys::Function>() {
            let _ = set_timeout.call2(&global, &resolve, &JsValue::from_f64(ms as f64));
        } else {
            let _ = resolve.call0(&JsValue::UNDEFINED);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

#[wasm_bindgen(start)]
pub fn start() {
    wasm_bindgen_futures::spawn_local(async move {
        let mut report = Report {
            lines: Vec::new(),
            failed: false,
        };
        run(&mut report).await;
        let _ = finish(!report.failed, report.lines).await;
    });
}

async fn finish(ok: bool, lines: Vec<String>) -> Result<(), Error> {
    #[derive(Serialize)]
    struct Args {
        ok: bool,
        lines: Vec<String>,
    }
    tauri_wasm_rs::ipc::invoke_void("finish", &Args { ok, lines }).await
}

async fn run(report: &mut Report) {
    report.push(
        true,
        "bridge",
        async {
            if is_tauri() {
                Ok(())
            } else {
                Err("__TAURI_INTERNALS__ is missing".into())
            }
        }
        .await,
    );

    report.push(
        true,
        "app.name",
        async {
            let name = tauri_wasm_rs::api::app::get_name().await.map_err(show)?;
            if name == "tauri-wasm-e2e" {
                Ok(())
            } else {
                Err(name)
            }
        }
        .await,
    );

    report.push(
        true,
        "app.version",
        async {
            let version = tauri_wasm_rs::api::app::get_version().await.map_err(show)?;
            if version.to_string() == "0.2.0" {
                Ok(())
            } else {
                Err(version.to_string())
            }
        }
        .await,
    );

    report.push(
        true,
        "app.tauri",
        async {
            let version = tauri_wasm_rs::api::app::get_tauri_version()
                .await
                .map_err(show)?;
            if version.major == 2 {
                Ok(())
            } else {
                Err(version.to_string())
            }
        }
        .await,
    );

    report.push(
        true,
        "app.identifier",
        async {
            let id = tauri_wasm_rs::api::app::get_identifier()
                .await
                .map_err(show)?;
            if id == "rs.tauri.wasm.e2e" {
                Ok(())
            } else {
                Err(id)
            }
        }
        .await,
    );

    report.push(
        true,
        "path.sep",
        async {
            let sep = path::sep().map_err(show)?;
            if sep.is_empty() {
                Err("empty".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "path.app_data",
        async {
            let dir = path::app_data_dir().await.map_err(show)?;
            if dir.is_empty() {
                Err("empty".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "os.platform",
        async {
            let platform = tauri_wasm_rs::plugin::os::platform().map_err(show)?;
            if platform.is_empty() {
                Err("empty".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "os.hostname",
        async {
            let host = tauri_wasm_rs::plugin::os::hostname().await.map_err(show)?;
            if host.is_empty() {
                Err("empty".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "convert_file_src",
        async {
            let url = convert_file_src("/tmp/e2e.txt", None).map_err(show)?;
            if url.is_empty() {
                Err("empty".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "event",
        async {
            let seen = Rc::new(Cell::new(false));
            let flag = seen.clone();
            let unlisten = event::listen("e2e-ping", move |event: Event<String>| {
                if event.payload == "pong" {
                    flag.set(true);
                }
            })
            .await
            .map_err(show)?;
            event::emit("e2e-ping", &"pong").await.map_err(show)?;
            for _ in 0..20 {
                if seen.get() {
                    break;
                }
                sleep(25).await;
            }
            drop(unlisten);
            if seen.get() {
                Ok(())
            } else {
                Err("event did not arrive".into())
            }
        }
        .await,
    );

    report.push(
        true,
        "window",
        async {
            let window = Window::get_current().map_err(show)?;
            let scale = window.scale_factor().await.map_err(show)?;
            if scale <= 0.0 {
                return Err(format!("scale {scale}"));
            }
            window.set_title("tauri-wasm e2e ran").await.map_err(show)?;
            let title = window.title().await.map_err(show)?;
            if title == "tauri-wasm e2e ran" {
                Ok(())
            } else {
                Err(title)
            }
        }
        .await,
    );

    report.push(
        true,
        "webview",
        async {
            let webview = Webview::get_current().map_err(show)?;
            if webview.label.is_empty() {
                Err("empty label".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "image",
        async {
            let image = Image::new(&[255, 0, 0, 255], 1, 1).await.map_err(show)?;
            let size = image.size().await.map_err(show)?;
            if size.width == 1 && size.height == 1 {
                Ok(())
            } else {
                Err(format!("{size:?}"))
            }
        }
        .await,
    );

    report.push(
        true,
        "menu",
        async {
            let item = MenuItem::menu_item(&MenuItemOptions {
                text: "Run".into(),
                id: None,
                enabled: Some(true),
                accelerator: None,
            })
            .await
            .map_err(show)?;
            let text = item.text().await.map_err(show)?;
            if text == "Run" { Ok(()) } else { Err(text) }
        }
        .await,
    );

    report.push(
        false,
        "menu.window",
        async {
            let menu = MenuItem::menu(&tauri_wasm_rs::api::menu::MenuOptions {
                id: Some("e2e".into()),
                items: None,
            })
            .await
            .map_err(show)?;
            menu.set_as_window_menu(Some("main")).await.map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        true,
        "fs",
        async {
            fs::mkdir("notes", true, Some(BaseDirectory::AppData))
                .await
                .map_err(show)?;
            let options = WriteFileOptions {
                create: Some(true),
                base_dir: Some(BaseDirectory::AppData),
                ..WriteFileOptions::default()
            };
            fs::write_text_file("notes/e2e.txt", "hello", Some(&options))
                .await
                .map_err(show)?;
            let text = fs::read_text_file("notes/e2e.txt", Some(BaseDirectory::AppData))
                .await
                .map_err(show)?;
            if text == "hello" { Ok(()) } else { Err(text) }
        }
        .await,
    );

    report.push(
        true,
        "store",
        async {
            let stored = store::load("e2e-store.json", None).await.map_err(show)?;
            stored.set("token", &"stored").await.map_err(show)?;
            let value: Option<String> = stored.get("token").await.map_err(show)?;
            if value.as_deref() == Some("stored") {
                Ok(())
            } else {
                Err(format!("{value:?}"))
            }
        }
        .await,
    );

    report.push(
        true,
        "http",
        async {
            let response = http::fetch(&Request::get(&format!("{HOST}/health")))
                .await
                .map_err(show)?;
            if response.status != 200 {
                return Err(format!("status {}", response.status));
            }
            let text = response.text().await.map_err(show)?;
            if text == "ok" { Ok(()) } else { Err(text) }
        }
        .await,
    );

    report.push(
        true,
        "shell",
        async {
            let output = Command::new("echo", ["e2e"])
                .execute()
                .await
                .map_err(show)?;
            let stdout = output.stdout.to_string();
            if stdout.contains("e2e") {
                Ok(())
            } else {
                Err(stdout)
            }
        }
        .await,
    );

    report.push(
        true,
        "sql",
        async {
            let db = Database::load(
                "sqlite:e2e.db",
                Some(&LoadOptions {
                    auto_create: Some(true),
                }),
            )
            .await
            .map_err(show)?;
            db.execute("create table if not exists items (n integer)", &[])
                .await
                .map_err(show)?;
            db.execute("delete from items", &[]).await.map_err(show)?;
            db.execute("insert into items (n) values (7)", &[])
                .await
                .map_err(show)?;
            let rows: Vec<serde_json::Value> =
                db.select("select n from items", &[]).await.map_err(show)?;
            if rows.first().and_then(|row| row.get("n")).is_some() {
                Ok(())
            } else {
                Err(format!("{rows:?}"))
            }
        }
        .await,
    );

    report.push(
        true,
        "log",
        async {
            log::log(LogLevel::Info, "e2e", &LogOptions::default())
                .await
                .map_err(show)
        }
        .await,
    );

    report.push(
        true,
        "clipboard",
        async {
            tauri_wasm_rs::plugin::clipboard_manager::write_text("clip", None)
                .await
                .map_err(show)?;
            let text = tauri_wasm_rs::plugin::clipboard_manager::read_text()
                .await
                .map_err(show)?;
            if text == "clip" { Ok(()) } else { Err(text) }
        }
        .await,
    );

    report.push(
        true,
        "notification",
        async {
            tauri_wasm_rs::plugin::notification::is_permission_granted()
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        true,
        "autostart",
        async {
            tauri_wasm_rs::plugin::autostart::is_enabled()
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        true,
        "shortcut",
        async {
            tauri_wasm_rs::plugin::global_shortcut::is_registered("CommandOrControl+Shift+E")
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        true,
        "deep-link",
        async {
            tauri_wasm_rs::plugin::deep_link::get_current()
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        true,
        "cli",
        async {
            tauri_wasm_rs::plugin::cli::get_matches()
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        true,
        "window-state",
        async {
            let name = tauri_wasm_rs::plugin::window_state::filename()
                .await
                .map_err(show)?;
            if name.is_empty() {
                Err("empty".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "positioner",
        async {
            positioner::move_window(Position::Center)
                .await
                .map_err(show)
        }
        .await,
    );

    report.push(
        true,
        "websocket",
        async {
            websocket::WebSocket::connect(
                &format!("ws://127.0.0.1:17321/ws"),
                None::<&ConnectionConfig>,
                |_| {},
            )
            .await
            .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        true,
        "upload",
        async {
            let options = WriteFileOptions {
                create: Some(true),
                base_dir: Some(BaseDirectory::AppData),
                ..WriteFileOptions::default()
            };
            fs::write_text_file("notes/upload.txt", "body", Some(&options))
                .await
                .map_err(show)?;
            let dir = path::app_data_dir().await.map_err(show)?;
            let path = format!("{dir}/notes/upload.txt");
            let url = upload::upload(
                &format!("{HOST}/upload"),
                &path,
                &[],
                HttpMethod::Post,
                |_| {},
            )
            .await
            .map_err(show)?;
            if url.is_empty() {
                Err("empty url".into())
            } else {
                Ok(())
            }
        }
        .await,
    );

    report.push(
        true,
        "stronghold",
        async {
            let hold = Stronghold::load("e2e.stronghold", "e2e-password")
                .await
                .map_err(show)?;
            let client = hold.create_client("e2e").await.map_err(show)?;
            client.store().insert("k", b"v", None).await.map_err(show)?;
            let value = client.store().get("k").await.map_err(show)?;
            hold.save().await.map_err(show)?;
            if value.as_deref() == Some(b"v".as_slice()) {
                Ok(())
            } else {
                Err(format!("{value:?}"))
            }
        }
        .await,
    );

    report.push(
        true,
        "geolocation",
        async {
            tauri_wasm_rs::plugin::geolocation::check_permissions()
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        false,
        "updater",
        async {
            tauri_wasm_rs::plugin::updater::check(None)
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        false,
        "biometric",
        async {
            tauri_wasm_rs::plugin::biometric::check_status()
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        false,
        "haptics",
        async {
            tauri_wasm_rs::plugin::haptics::selection_feedback()
                .await
                .map_err(show)?;
            Ok(())
        }
        .await,
    );

    report.push(
        false,
        "barcode",
        async {
            match tauri_wasm_rs::plugin::barcode_scanner::check_permissions().await {
                Ok(_) => Ok(()),
                Err(err) => Err(show(err)),
            }
        }
        .await,
    );

    report.push(
        false,
        "nfc",
        async {
            match tauri_wasm_rs::plugin::nfc::is_available().await {
                Ok(_) => Ok(()),
                Err(err) => Err(show(err)),
            }
        }
        .await,
    );

    report.push(
        false,
        "tray",
        async {
            let mut options = TrayIconOptions::default();
            options.tooltip = Some("e2e".into());
            let icon = TrayIcon::new(options).await.map_err(show)?;
            icon.set_tooltip(Some("e2e")).await.map_err(show)?;
            Ok(())
        }
        .await,
    );
}
