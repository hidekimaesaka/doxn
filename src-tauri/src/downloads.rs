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
        .or_else(|| local_tool_path(tool))
}

fn executable(tool: &str) -> std::ffi::OsString {
    configured_tool_path(tool)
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

fn friendly_error(stderr: &str) -> String {
    let lower = stderr.to_ascii_lowercase();
    if lower.contains("ffmpeg") && (lower.contains("not found") || lower.contains("missing")) {
        return "ffmpeg não encontrado. Instale o ffmpeg e tente novamente.".into();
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
        return "O YouTube mudou a extração de formatos. Atualize o yt-dlp e instale um runtime JavaScript.".into();
    }
    if lower.contains("http error 403") || lower.contains("http error 429") {
        return "O YouTube recusou uma requisição de mídia (HTTP 403/429); uma faixa de vídeo ou áudio pode ter ficado incompleta. Feche e tente novamente. Se persistir, confira os detalhes técnicos."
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
pub async fn download(
    app: tauri::AppHandle,
    url: String,
    quality: String,
    format: Option<String>,
    webview: tauri::Webview,
    events: Option<tauri::ipc::JavaScriptChannelId>,
) -> Result<(), String> {
    let events = events.map(|id| id.channel_on(webview));
    let url = crate::providers::youtube::video_url(&url)?;
    let selector = format_selector(&quality)?;
    let folder = app
        .path()
        .download_dir()
        .map_err(|_| "Pasta Downloads indisponível.")?;
    let format = format.unwrap_or_else(|| "mp4".into());
    if !matches!(format.as_str(), "mp4" | "mkv" | "m4a" | "mp3") {
        return Err("Formato inválido.".into());
    }
    let session = app.state::<crate::transfer::Session>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = Command::new(executable("yt-dlp"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        if let Some(deno) = configured_tool_path("deno") {
            command
                .arg("--js-runtimes")
                .arg(format!("deno:{}", deno.display()));
        }
        command.args([
            "--ignore-config",
            "--no-playlist",
            "--remote-components",
            "ejs:github",
            "--windows-filenames",
            "--no-overwrites",
        ]);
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
    use super::{failure_message, format_selector, friendly_error};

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
        assert!(friendly_error("ffmpeg was not found").contains("Instale o ffmpeg"));
        assert!(friendly_error("Unable to download webpage: timed out").contains("internet"));
        assert!(friendly_error("Private video").contains("Vídeo indisponível"));
        assert!(friendly_error("Signature extraction failed").contains("runtime JavaScript"));
        assert!(friendly_error("HTTP Error 403: Forbidden").contains("faixa de vídeo ou áudio"));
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
