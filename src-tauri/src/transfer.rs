use std::{
    collections::VecDeque,
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
    sync::{mpsc, Arc, Condvar, Mutex},
    thread,
    time::Duration,
};
use tauri::ipc::Channel;

#[derive(Clone, Default)]
pub struct Session {
    active: Arc<Mutex<Option<mpsc::Sender<Action>>>>,
    stopped: Arc<Condvar>,
}

impl Session {
    pub fn cancel_on_exit(&self) {
        let active = self.active.lock().unwrap();
        if let Some(tx) = active.as_ref() {
            let _ = tx.send(Action::Cancel);
            drop(
                self.stopped
                    .wait_while(active, |job| job.is_some())
                    .unwrap(),
            );
        }
    }
}

enum Action {
    Pause,
    Resume,
    Cancel,
}

#[tauri::command]
pub fn control(session: tauri::State<'_, Session>, action: &str) -> Result<(), String> {
    let action = match action {
        "pause" => Action::Pause,
        "resume" => Action::Resume,
        "cancel" => Action::Cancel,
        _ => return Err("Ação desconhecida.".into()),
    };
    session
        .active
        .lock()
        .unwrap()
        .as_ref()
        .ok_or("Nenhuma transferência ativa.")?
        .send(action)
        .map_err(|_| "Transferência encerrada.".into())
}

struct Lease(Session);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.active.lock().unwrap().take();
        self.0.stopped.notify_all();
    }
}

fn stop(child: &mut Child) {
    // Stop the downloader and its ffmpeg/helpers before touching partial files.
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .status();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .creation_flags(0x08000000)
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .output();
    }
    let _ = child.kill();
    let _ = child.wait();
}

pub fn run(
    session: Session,
    mut command: Command,
    folder: &Path,
    url: &str,
    channel: Option<Channel<String>>,
    failure: fn(&str) -> String,
) -> Result<(), String> {
    let (sender, actions) = mpsc::channel();
    {
        let mut active = session.active.lock().unwrap();
        if active.is_some() {
            return Err("Já existe um download ativo.".into());
        }
        *active = Some(sender);
    }
    let _lease = Lease(session);
    std::fs::create_dir_all(folder).map_err(|e| format!("Pasta Downloads: {e}"))?;
    let temp = tempfile::Builder::new()
        .prefix(".katch-")
        .tempdir_in(folder)
        .map_err(|e| format!("Não foi possível preparar o download: {e}"))?;
    let emit = |line: String| {
        if let Some(channel) = &channel {
            let _ = channel.send(line);
        }
    };
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.args(["--no-simulate","--no-quiet","--progress","--newline","--output-na-placeholder","null","--progress-delta","0.3",
        "--print",r#"before_dl:META {"title":%(title)j,"thumb":%(thumbnail)j,"height":%(height)j,"duration":%(duration)j}"#,
        "--progress-template",r#"download:DATA {"bytes":%(progress.downloaded_bytes)j,"total":%(progress.total_bytes)j,"estimate":%(progress.total_bytes_estimate)j,"speed":%(progress.speed)j,"eta":%(progress.eta)j,"track":%(info.format_id)j}"#,
        "--print","post_process:PROCESS","--print","after_move:FILE %(filepath)j",
        "-P"]).arg(folder).arg("-P").arg(format!("temp:{}",temp.path().display())).arg("--").arg(url)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // Resuming reuses this job's .part files. No partial track is published as a final file.
    'attempt: loop {
        emit("ANALYZE".into());
        let mut child = command
            .spawn()
            .map_err(|e| {
                let message = if e.kind() == std::io::ErrorKind::NotFound {
                    "Não foi possível localizar o componente de download. Reinstale o Katch ou confira a configuração personalizada."
                } else {
                    "Não consegui iniciar o yt-dlp. Confira a instalação e as permissões."
                };
                format!("{message}\n\n---DETAILS---\n{e}")
            })?;
        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        let reader = thread::spawn(move || {
            let mut tail = VecDeque::new();
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                tail.push_back(line);
                if tail.len() > 8 {
                    tail.pop_front();
                }
            }
            tail.into_iter().collect::<Vec<_>>().join("\n")
        });
        let output = thread::spawn({
            let channel = channel.clone();
            move || {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    if let Some(channel) = &channel {
                        if line.starts_with("META ")
                            || line.starts_with("DATA ")
                            || line.starts_with("FILE ")
                            || line == "PROCESS"
                        {
                            let _ = channel.send(line);
                        }
                    }
                }
            }
        });
        let paused = loop {
            if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                let _ = output.join();
                let log = reader.join().unwrap_or_default();
                return if status.success() {
                    Ok(())
                } else {
                    Err(failure(&log))
                };
            }
            match actions.recv_timeout(Duration::from_millis(80)) {
                Ok(Action::Pause) => break true,
                Ok(Action::Cancel) => break false,
                _ => (),
            }
        };
        stop(&mut child);
        let _ = output.join();
        let _ = reader.join();
        if paused {
            emit("PAUSED".into());
            loop {
                match actions.recv() {
                    Ok(Action::Resume) => continue 'attempt,
                    Ok(Action::Pause) => continue,
                    _ => break,
                }
            }
        }
        emit("CANCELED".into());
        return Err("Download cancelado.".into());
    }
}

#[cfg(test)]
mod tests {
    use super::{run, Session};
    use std::process::Command;

    #[test]
    fn missing_downloader_is_actionable_and_releases_session() {
        let folder = tempfile::tempdir().unwrap();
        let session = Session::default();
        for _ in 0..2 {
            let error = run(
                session.clone(),
                Command::new(folder.path().join("missing-yt-dlp")),
                folder.path(),
                "https://example.invalid/",
                None,
                str::to_owned,
            )
            .unwrap_err();
            assert!(error.contains("Reinstale o Katch"), "{error}");
        }
    }
}
