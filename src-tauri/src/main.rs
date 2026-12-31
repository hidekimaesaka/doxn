#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod downloads;
mod providers;
mod settings;
mod startup;
mod transfer;
mod updater;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .manage(transfer::Session::default())
        .manage(startup::StartupManager::default())
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                        file_name: Some("katch".into()),
                    }),
                ])
                .build(),
        )
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            startup::watch_ready(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                window.state::<transfer::Session>().cancel_on_exit();
            }
        })
        .invoke_handler(tauri::generate_handler![
            downloads::download,
            downloads::preview,
            downloads::open_download,
            settings::get_download_dir,
            settings::choose_download_dir,
            settings::set_download_dir,
            transfer::control,
            startup::startup_begin
        ])
        .run(tauri::generate_context!())
        .expect("Não foi possível iniciar o Katch");
}
