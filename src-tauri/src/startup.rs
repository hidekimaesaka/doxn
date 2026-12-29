use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;
use tauri::{Emitter, Manager};

#[derive(Default)]
pub struct StartupManager {
    started: Arc<AtomicBool>,
}

#[derive(Clone, Serialize)]
pub struct StartupStatus {
    pub state: &'static str,
    pub progress: Option<f64>,
}

pub fn report(app: &tauri::AppHandle, state: &'static str, progress: Option<f64>) {
    let _ = app.emit_to(
        "splash",
        "startup-status",
        StartupStatus { state, progress },
    );
}

fn show_main(app: &tauri::AppHandle) {
    report(app, "launching", None);
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window.show() {
            log::error!("could not show main window: {error}");
            if let Some(splash) = app.get_webview_window("splash") {
                let _ = splash.set_closable(true);
            }
            return;
        }
        log::info!("main window displayed");
        let _ = window.set_focus();
        if let Some(splash) = app.get_webview_window("splash") {
            let _ = splash.destroy();
        }
    } else {
        log::error!("main window not found");
    }
}

pub fn watch_ready(app: tauri::AppHandle) {
    let started = app.state::<StartupManager>().started.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(8)).await;
        if started
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            log::warn!("splash did not signal readiness; opening installed app");
            show_main(&app);
        }
    });
}

#[tauri::command]
pub fn startup_begin(window: tauri::WebviewWindow, app: tauri::AppHandle) {
    if window.label() != "splash" {
        return;
    }
    let started = app.state::<StartupManager>().started.clone();
    if started
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    tauri::async_runtime::spawn(async move {
        report(&app, "checking", None);
        let worker = app.clone();
        let result =
            tauri::async_runtime::spawn(
                async move { crate::updater::check_and_install(&worker).await },
            )
            .await;
        match result {
            Ok(Ok(true)) => {
                log::info!("update installed; restarting");
                app.restart();
            }
            Ok(Ok(false)) => show_main(&app),
            Ok(Err(error)) => {
                log::warn!("update failed: {error}; opening installed app");
                show_main(&app);
            }
            Err(error) => {
                log::error!("update task stopped unexpectedly: {error}");
                show_main(&app);
            }
        }
    });
}
