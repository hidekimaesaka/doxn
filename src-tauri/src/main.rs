#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod downloads;
mod providers;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![downloads::download])
        .run(tauri::generate_context!())
        .expect("Não foi possível iniciar o doxn");
}
