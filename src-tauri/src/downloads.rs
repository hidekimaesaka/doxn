use serde::Serialize;
use std::{path::PathBuf, process::Command};
use tauri::Manager;

fn local_tool_path(tool: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)?;
    let candidates = match tool {
        "yt-dlp" => vec![
            home.join(".local/share/katch/yt-dlp-venv/bin/yt-dlp"),
            home.join("AppData/Local/katch/yt-dlp-venv/Scripts/yt-dlp.exe"),
            home.join(".local/share/doxn/yt-dlp-venv/bin/yt-dlp"),
            home.join("AppData/Local/doxn/yt-dlp-venv/Scripts/yt-dlp.exe"),
        ],
        "deno" => vec![home.join(".deno/bin/deno"), home.join(".deno/bin/deno.exe")],
        _ => return None,
    };
    candidates.into_iter().find(|path| path.is_file())
}

fn configured_tool_path(tool: &str) -> Option<PathBuf> {
    let (new_name, old_name) = if tool == "yt-dlp" {
        ("KATCH_YT_DLP", "DOXN_YT_DLP")
    } else {
        ("KATCH_DENO", "DOXN_DENO")
    };
    std::env::var_os(new_name)
        .or_else(|| std::env::var_os(old_name))
        .map(PathBuf::from)
}

fn bundled_in(directory: &std::path::Path, tool: &str) -> Option<PathBuf> {
    let path = directory.join(format!("katch-{tool}{}", std::env::consts::EXE_SUFFIX));
    path.is_file().then_some(path)
}

fn bundled_tool(tool: &str) -> Option<PathBuf> {
    let installed = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().and_then(|dir| bundled_in(dir, tool)));
    if installed.is_some() {
        return installed;
    }
    #[cfg(debug_assertions)]
    {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("binaries")
            .join(format!(
                "katch-{tool}-{}{}",
                env!("KATCH_TARGET"),
                std::env::consts::EXE_SUFFIX
            ));
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn executable(tool: &str) -> std::ffi::OsString {
    configured_tool_path(tool)
        .or_else(|| bundled_tool(tool))
        .or_else(|| local_tool_path(tool))
        .map(Into::into)
        .unwrap_or_else(|| tool.into())
}

fn format_selector(quality: &str) -> Result<String, String> {
    let height = match quality {
        "best" => "",
        "2160" | "1440" | "1080" | "720" | "480" | "360" => quality,
        _ => return Err("Qualidade inválida.".into()),
    };
    let height_filter = if height.is_empty() {
        String::new()
    } else {
        format!("[height<={height}]")
    };
    Ok(format!(
        "bv{height_filter}[protocol=https]+ba[protocol=https]/b{height_filter}[protocol=https]/bv{height_filter}+ba/b{height_filter}"
    ))
}

fn configure_provider(command: &mut Command, provider: crate::providers::Provider) {
    match provider {
        crate::providers::Provider::Twitter => {
            command.args(["--playlist-items", "1"]);
        }
        crate::providers::Provider::TikTok => {
            command.args(["--use-extractors", "tiktok,vm.tiktok"]);
        }
        crate::providers::Provider::YouTube => {}
    }
}

fn friendly_error(stderr: &str) -> String {
    let lower = stderr.to_ascii_lowercase();
    if lower.contains("sign in to confirm you’re not a bot")
        || lower.contains("sign in to confirm you're not a bot")
        || lower.contains("sign in to confirm you are not a bot")
    {
        return "O YouTube está exigindo uma verificação de acesso e recusou o download sem autenticação. O Katch não usa sua conta do navegador. Tente novamente mais tarde; se o problema persistir, confira se há uma atualização do Katch.".into();
    }
    if lower.contains("ffmpeg") && (lower.contains("not found") || lower.contains("missing")) {
        return "O FFmpeg não está disponível. Reinstale o Katch e tente novamente.".into();
    }
    if lower.contains("permission denied")
        || lower.contains("no space left on device")
        || lower.contains("read-only file system")
    {
        return "Não foi possível gravar o download. Confira as permissões e o espaço disponível na pasta escolhida.".into();
    }
    if lower.contains("unable to download webpage")
        || lower.contains("network is unreachable")
        || lower.contains("temporary failure in name resolution")
        || lower.contains("timed out")
    {
        return "Falha de conexão. Verifique sua internet e tente novamente.".into();
    }
    if lower.contains("video unavailable")
        || lower.contains("private video")
        || lower.contains("is not available")
    {
        return "Vídeo indisponível. Confira o link e se o vídeo pode ser acessado.".into();
    }
    if lower.contains("requested format is not available") {
        return "Não encontrei um formato compatível para este vídeo. Atualize o yt-dlp e tente novamente.".into();
    }
    if lower.contains("signature extraction failed")
        || lower.contains("nsig extraction failed")
        || lower.contains("javascript runtime")
    {
        return "O YouTube mudou a extração de formatos. Atualize o Katch e tente novamente."
            .into();
    }
    if lower.contains("http error 403") || lower.contains("http error 429") {
        return "O serviço recusou uma requisição (HTTP 403/429). Tente novamente mais tarde e, se persistir, confira os detalhes técnicos."
            .into();
    }
    let summary = stderr
        .lines()
        .rev()
        .find(|line| line.contains("ERROR:"))
        .map(|line| line.trim().trim_start_matches("ERROR:").trim().to_owned())
        .filter(|line| !line.is_empty())
        .unwrap_or_else(|| "O processo de download falhou.".into());
    summary.chars().take(240).collect()
}

fn failure_message(stderr: &str) -> String {
    let summary = friendly_error(stderr);
    let details = stderr
        .lines()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");
    let details: String = details.chars().take(1800).collect();
    if details.trim().is_empty() {
        summary
    } else {
        format!("{summary}\n\n---DETAILS---\n{details}")
    }
}

#[tauri::command]
pub fn open_download(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let requested = PathBuf::from(path);
    let requested = if requested.is_absolute() {
        requested
    } else {
        crate::settings::legacy_download_path(&app, &requested)?
    };
    let file = requested
        .canonicalize()
        .map_err(|_| "Arquivo não encontrado na pasta original.".to_string())?;
    if !file.is_file() || !crate::settings::is_approved_path(&app, &file)? {
        return Err("Não foi possível abrir a pasta deste arquivo.".into());
    }
    let folder = file
        .parent()
        .ok_or("A pasta deste arquivo não está disponível.")?;
    crate::settings::open_folder(folder)
}

#[derive(Serialize)]
pub struct Preview {
    pub title: Option<String>,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
}

fn downloader_command() -> Command {
    let mut command = Command::new(executable("yt-dlp"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    if let Some(deno) = configured_tool_path("deno")
        .or_else(|| bundled_tool("deno"))
        .or_else(|| local_tool_path("deno"))
    {
        command
            .arg("--js-runtimes")
            .arg(format!("deno:{}", deno.display()));
    }
    command
}

#[tauri::command]
pub async fn preview(url: String) -> Result<Preview, String> {
    let (provider, url) = crate::providers::video_url(&url)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = downloader_command();
        command.args([
            "--ignore-config",
            "--no-playlist",
            "--skip-download",
            "--dump-single-json",
            "--no-warnings",
            "--remote-components",
            "ejs:github",
            "--socket-timeout",
            "10",
            "--retries",
            "0",
            "--extractor-retries",
            "0",
        ]);
        configure_provider(&mut command, provider);
        let output = command
            .arg("--")
            .arg(url)
            .output()
            .map_err(|_| "Não foi possível consultar a prévia deste link.".to_string())?;
        if !output.status.success() {
            return Err("A prévia não está disponível para este link.".into());
        }
        let mut data: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|_| "A prévia não está disponível para este link.".to_string())?;
        if data.get("entries").is_some() {
            data = data
                .get("entries")
                .and_then(serde_json::Value::as_array)
                .and_then(|entries| entries.first())
                .cloned()
                .ok_or("A prévia não está disponível para este link.")?;
        }
        let title = data
            .get("title")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
        let thumbnail = data
            .get("thumbnail")
            .and_then(serde_json::Value::as_str)
            .filter(|value| value.starts_with("https://"))
            .map(str::to_owned);
        let duration = data.get("duration").and_then(serde_json::Value::as_f64);
        if title.is_none() && thumbnail.is_none() && duration.is_none() {
            return Err("A prévia não está disponível para este link.".into());
        }
        Ok(Preview {
            title,
            thumbnail,
            duration,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn download(
    app: tauri::AppHandle,
    url: String,
    quality: String,
    format: Option<String>,
    webview: tauri::Webview,
    events: Option<tauri::ipc::JavaScriptChannelId>,
) -> Result<(), String> {
    let events = events.map(|id| id.channel_on(webview));
    let (provider, url) = crate::providers::video_url(&url)?;
    let selector = format_selector(&quality)?;
    let folder = crate::settings::resolve_download_dir(&app)?;
    let format = format.unwrap_or_else(|| "mp4".into());
    if !matches!(format.as_str(), "mp4" | "mkv" | "m4a" | "mp3") {
        return Err("Formato inválido.".into());
    }
    let session = app.state::<crate::transfer::Session>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = downloader_command();
        if let Some(ffmpeg) = bundled_tool("ffmpeg") {
            command.arg("--ffmpeg-location").arg(ffmpeg);
        }
        command.args([
            "--ignore-config",
            "--no-playlist",
            "--remote-components",
            "ejs:github",
            "--windows-filenames",
            "--no-overwrites",
        ]);
        configure_provider(&mut command, provider);
        if matches!(format.as_str(), "m4a" | "mp3") {
            command.args(["-f", "ba/b", "-x", "--audio-format", &format]);
        } else {
            command.args([
                "-f",
                &selector,
                "--merge-output-format",
                &format,
                "--remux-video",
                &format,
            ]);
        }
        crate::transfer::run(session, command, &folder, &url, events, failure_message)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::{bundled_in, configure_provider, failure_message, format_selector, friendly_error};

    #[test]
    fn bundled_tools_use_unique_app_specific_names() {
        let dir = tempfile::tempdir().unwrap();
        assert!(bundled_in(dir.path(), "yt-dlp").is_none());
        let path = dir
            .path()
            .join(format!("katch-yt-dlp{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&path, b"test").unwrap();
        assert_eq!(bundled_in(dir.path(), "yt-dlp"), Some(path));
    }

    #[test]
    fn twitter_selects_only_first_playlist_entry() {
        let mut command = std::process::Command::new("yt-dlp");
        configure_provider(&mut command, crate::providers::Provider::Twitter);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["--playlist-items", "1"]
        );
    }

    #[test]
    fn tiktok_limits_extractors_to_video_and_short_links() {
        let mut command = std::process::Command::new("yt-dlp");
        configure_provider(&mut command, crate::providers::Provider::TikTok);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["--use-extractors", "tiktok,vm.tiktok"]
        );
    }

    #[test]
    fn highest_quality_has_no_resolution_ceiling() {
        assert_eq!(
            format_selector("best").unwrap(),
            "bv[protocol=https]+ba[protocol=https]/b[protocol=https]/bv+ba/b"
        );
    }

    #[test]
    fn quality_options_are_maximum_height_caps() {
        for height in ["2160", "1440", "1080", "720", "480", "360"] {
            assert_eq!(
                format_selector(height).unwrap(),
                format!(
                    "bv[height<={height}][protocol=https]+ba[protocol=https]/b[height<={height}][protocol=https]/bv[height<={height}]+ba/b[height<={height}]"
                )
            );
        }
        assert!(format_selector("999").is_err());
    }

    #[test]
    fn download_failures_are_actionable_without_leaking_raw_logs() {
        assert!(friendly_error("ffmpeg was not found").contains("Reinstale o Katch"));
        assert!(friendly_error("Unable to download webpage: timed out").contains("internet"));
        assert!(friendly_error("Private video").contains("Vídeo indisponível"));
        assert!(friendly_error("ERROR: Permission denied").contains("permissões"));
        assert!(friendly_error("ERROR: No space left on device").contains("espaço"));
        assert!(friendly_error("Signature extraction failed").contains("Atualize o Katch"));
        assert!(friendly_error("HTTP Error 403: Forbidden").contains("serviço recusou"));
        for message in [
            "Sign in to confirm you’re not a bot",
            "Sign in to confirm you're not a bot",
            "Sign in to confirm you are not a bot",
        ] {
            assert!(friendly_error(message).contains("verificação de acesso"));
            assert!(!friendly_error(message).contains("--cookies"));
        }
        assert!(friendly_error("some unrecognized internal response").contains("processo"));
    }

    #[test]
    fn detailed_errors_keep_a_short_summary_and_bounded_logs() {
        let error = failure_message("WARNING: test\nERROR: failed to download\n");
        assert!(error.starts_with("failed to download"));
        assert!(error.contains("---DETAILS---"));

        let long_log = format!("ERROR: failed\n{}", "x".repeat(5000));
        assert!(failure_message(&long_log).chars().count() < 1900);
    }
}
