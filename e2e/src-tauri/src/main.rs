#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri_wasm_e2e::run();
}
