use std::process::{Command, Stdio};
use tauri::Manager;

#[tauri::command]
pub async fn download(app: tauri::AppHandle, url: String, quality: String) -> Result<(), String> {
    let url = crate::providers::youtube::video_url(&url)?;
    let limit = match quality.as_str() {
        "best" => String::new(),
        "2160" | "1440" | "1080" | "720" | "480" | "360" => format!("[height<={quality}]"),
        _ => return Err("Qualidade inválida.".into()),
    };
    let folder = app.path().download_dir().map_err(|_| "Pasta Downloads indisponível.")?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = Command::new("yt-dlp");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let result = command.args(["--ignore-config", "--no-playlist", "--no-progress",
            "--windows-filenames", "--no-overwrites", "--merge-output-format", "mp4",
            "--remux-video", "mp4", "-f", &format!("bv{limit}+ba/b{limit}"), "-P"])
            .arg(folder).arg("--").arg(url).stdout(Stdio::null()).output()
            .map_err(|e| format!("Não foi possível iniciar yt-dlp. Confira a instalação: {e}"))?;
        if result.status.success() { return Ok(()); }
        let stderr = String::from_utf8_lossy(&result.stderr);
        Err(format!("Falha no download: {}", stderr.lines().last().unwrap_or("tente novamente.")))
    }).await.map_err(|e| e.to_string())?
}
