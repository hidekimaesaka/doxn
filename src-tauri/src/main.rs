#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod downloads;
mod providers;
mod transfer;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .manage(transfer::Session::default())
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                window.state::<transfer::Session>().cancel_on_exit();
            }
        })
        .invoke_handler(tauri::generate_handler![
            downloads::download,
            downloads::open_download,
            transfer::control
        ])
        .run(tauri::generate_context!())
        .expect("Não foi possível iniciar o Katch");
}
