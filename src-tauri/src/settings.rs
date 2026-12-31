use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    process::Command,
};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

#[derive(Default, Serialize, Deserialize)]
struct Preferences {
    #[serde(default)]
    download_dir: Option<PathBuf>,
    #[serde(default)]
    approved_dirs: Vec<PathBuf>,
}

#[derive(Serialize)]
pub struct DownloadDirectory {
    path: String,
    is_default: bool,
    available: bool,
}

fn preferences_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|dir| dir.join("settings.json"))
        .map_err(|error| format!("Não foi possível acessar as configurações: {error}"))
}

fn read_preferences(app: &AppHandle) -> Result<Preferences, String> {
    let path = preferences_path(app)?;
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|error| format!("As configurações de pasta estão inválidas: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(error) => Err(format!("Não foi possível ler as configurações: {error}")),
    }
}

fn write_preferences(app: &AppHandle, preferences: &Preferences) -> Result<(), String> {
    let path = preferences_path(app)?;
    let directory = path
        .parent()
        .ok_or("Pasta de configurações indisponível.")?;
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("Não foi possível salvar as configurações: {error}"))?;
    let temp = tempfile::NamedTempFile::new_in(directory)
        .map_err(|error| format!("Não foi possível salvar as configurações: {error}"))?;
    serde_json::to_writer_pretty(temp.as_file(), preferences)
        .map_err(|error| format!("Não foi possível salvar as configurações: {error}"))?;
    temp.persist(&path)
        .map_err(|error| format!("Não foi possível salvar as configurações: {}", error.error))?;
    Ok(())
}

fn default_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .download_dir()
        .map_err(|_| "Pasta Downloads indisponível.".into())
}

fn is_writable_dir(path: &Path) -> bool {
    path.is_dir()
        && tempfile::Builder::new()
            .prefix(".katch-check-")
            .tempfile_in(path)
            .is_ok()
}

fn is_legacy_filename(name: &Path) -> bool {
    let mut components = name.components();
    matches!(components.next(), Some(std::path::Component::Normal(_)))
        && components.next().is_none()
}

pub fn resolve_download_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let preferences = read_preferences(app)?;
    let path = match preferences.download_dir {
        Some(path) => path,
        None => default_dir(app)?,
    };
    if !path.is_dir() {
        return Err(
            "A pasta selecionada não está disponível. Escolha outra pasta em Configurações.".into(),
        );
    }
    if !is_writable_dir(&path) {
        return Err(
            "Não é possível gravar na pasta selecionada. Escolha outra pasta em Configurações."
                .into(),
        );
    }
    path.canonicalize().map_err(|_| {
        "A pasta selecionada não está disponível. Escolha outra pasta em Configurações.".into()
    })
}

#[tauri::command]
pub fn get_download_dir(app: AppHandle) -> Result<DownloadDirectory, String> {
    let preferences = read_preferences(&app)?;
    let default = default_dir(&app)?;
    let is_default = preferences.download_dir.is_none();
    let path = preferences.download_dir.unwrap_or(default);
    let available = is_writable_dir(&path);
    Ok(DownloadDirectory {
        path: path.to_string_lossy().into_owned(),
        is_default,
        available,
    })
}

#[tauri::command]
pub async fn choose_download_dir(app: AppHandle) -> Result<Option<String>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Escolher pasta de downloads")
        .pick_folder(move |selected| {
            let selected = selected
                .map(|path| path.into_path().map_err(|error| error.to_string()))
                .transpose();
            let _ = sender.send(selected);
        });
    let selected = receiver
        .await
        .map_err(|_| "O seletor de pasta foi encerrado.".to_string())??;
    Ok(selected.map(|path| path.to_string_lossy().into_owned()))
}

#[tauri::command]
pub fn set_download_dir(app: AppHandle, path: Option<String>) -> Result<DownloadDirectory, String> {
    let mut preferences = read_preferences(&app)?;
    let selected = match path {
        Some(path) => {
            let selected = PathBuf::from(path)
                .canonicalize()
                .map_err(|_| "A pasta selecionada não está disponível.".to_string())?;
            if !selected.is_dir() {
                return Err("Escolha uma pasta existente.".into());
            }
            if !is_writable_dir(&selected) {
                return Err("Não é possível gravar na pasta selecionada.".into());
            }
            if !preferences.approved_dirs.contains(&selected) {
                preferences.approved_dirs.push(selected.clone());
            }
            Some(selected)
        }
        None => None,
    };
    preferences.download_dir = selected.clone();
    write_preferences(&app, &preferences)?;
    let path = selected.unwrap_or(default_dir(&app)?);
    Ok(DownloadDirectory {
        available: is_writable_dir(&path),
        is_default: preferences.download_dir.is_none(),
        path: path.to_string_lossy().into_owned(),
    })
}

pub fn is_approved_path(app: &AppHandle, file: &Path) -> Result<bool, String> {
    let preferences = read_preferences(app)?;
    let mut approved_dirs = preferences.approved_dirs;
    approved_dirs.push(default_dir(app)?);
    for directory in approved_dirs {
        if let Ok(directory) = directory.canonicalize() {
            if file.starts_with(directory) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub fn legacy_download_path(app: &AppHandle, name: &Path) -> Result<PathBuf, String> {
    if !is_legacy_filename(name) {
        return Err("Arquivo não encontrado.".into());
    }
    default_dir(app).map(|directory| directory.join(name))
}

pub fn open_folder(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut command = Command::new("explorer.exe");
    #[cfg(not(target_os = "windows"))]
    let mut command = Command::new("xdg-open");
    command
        .arg(path)
        .spawn()
        .map_err(|_| "Não foi possível abrir a pasta no gerenciador de arquivos.".to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{is_legacy_filename, is_writable_dir};
    use std::path::Path;

    #[test]
    fn writable_directory_probe_leaves_no_files_behind() {
        let directory = tempfile::tempdir().unwrap();
        assert!(is_writable_dir(directory.path()));
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
    }

    #[test]
    fn legacy_history_path_only_accepts_a_single_filename_component() {
        assert!(is_legacy_filename(Path::new("video.mp4")));
        assert!(is_legacy_filename(Path::new("áudio final.mp3")));
        assert!(!is_legacy_filename(Path::new("../outside.mp4")));
        assert!(!is_legacy_filename(Path::new("subdir/video.mp4")));
        assert!(!is_legacy_filename(Path::new("/tmp/video.mp4")));
    }
}
