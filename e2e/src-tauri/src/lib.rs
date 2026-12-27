mod server;

use tauri::Manager;

/// The webview calls this once the suite has finished. The process then exits.
#[tauri::command]
fn finish(app: tauri::AppHandle, ok: bool, lines: Vec<String>) {
    let report = lines.join("\n");
    println!("{report}");
    if let Ok(path) = std::env::var("E2E_REPORT") {
        let _ = std::fs::write(path, report);
    }
    app.exit(if ok { 0 } else { 1 });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    server::spawn();

    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .plugin(tauri_plugin_upload::init())
        .plugin(tauri_plugin_websocket::init())
        .plugin(
            tauri_plugin_stronghold::Builder::new(|password| {
                let mut key = password.as_bytes().to_vec();
                key.resize(32, 0);
                key
            })
            .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_cli::init())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_geolocation::init())
        .plugin(tauri_plugin_biometric::init())
        .plugin(tauri_plugin_haptics::init())
        .setup(|app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(90));
                eprintln!("e2e timed out waiting for the webview");
                handle.exit(1);
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![finish])
        .run(tauri::generate_context!())
        .expect("error while running the e2e app");
}
