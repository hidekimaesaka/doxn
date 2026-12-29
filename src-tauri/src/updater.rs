use std::time::Duration;
use tauri_plugin_updater::UpdaterExt;

const CHECK_TIMEOUT: Duration = Duration::from_secs(12);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);
const PUBLIC_KEY: Option<&str> = option_env!("KATCH_UPDATER_PUBLIC_KEY");

fn supports_updating(appimage: bool, nsis: bool, windows: bool) -> bool {
    if windows {
        nsis
    } else {
        appimage
    }
}

fn is_supported_install() -> bool {
    #[cfg(target_os = "linux")]
    {
        supports_updating(std::env::var_os("APPIMAGE").is_some(), false, false)
    }
    #[cfg(target_os = "windows")]
    {
        let nsis = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(|dir| dir.join("uninstall.exe").is_file()))
            .unwrap_or(false);
        supports_updating(false, nsis, true)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        false
    }
}

#[cfg(debug_assertions)]
fn test_origin() -> Option<url::Url> {
    let url = url::Url::parse(&std::env::var("KATCH_TEST_UPDATE_ORIGIN").ok()?).ok()?;
    if url.scheme() == "http"
        && url.host_str() == Some("127.0.0.1")
        && url.port().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
    {
        Some(url)
    } else {
        None
    }
}

fn trusted_download(url: &url::Url) -> bool {
    let github = url.scheme() == "https"
        && url.host_str() == Some("github.com")
        && url
            .path()
            .starts_with("/hidekimaesaka/katch/releases/download/")
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none();
    #[cfg(debug_assertions)]
    {
        github
            || test_origin().is_some_and(|origin| {
                url.scheme() == origin.scheme()
                    && url.host_str() == origin.host_str()
                    && url.port() == origin.port()
                    && url.username().is_empty()
                    && url.password().is_none()
            })
    }
    #[cfg(not(debug_assertions))]
    {
        github
    }
}

pub async fn check_and_install(app: &tauri::AppHandle) -> Result<bool, String> {
    let Some(key) = PUBLIC_KEY.filter(|value| !value.trim().is_empty()) else {
        log::warn!("no public key configured; updates disabled");
        return Ok(false);
    };
    if !is_supported_install() {
        log::info!("installation is not AppImage or NSIS; updates disabled");
        return Ok(false);
    }
    let builder = app.updater_builder().pubkey(key).timeout(CHECK_TIMEOUT);
    #[cfg(debug_assertions)]
    let builder = if let Some(origin) = test_origin() {
        log::warn!("using local debug update endpoint");
        builder
            .endpoints(vec![origin
                .join("latest.json")
                .map_err(|error| error.to_string())?])
            .map_err(|error| error.to_string())?
    } else {
        builder
    };
    let updater = builder.build().map_err(|error| error.to_string())?;
    let mut update = match tokio::time::timeout(CHECK_TIMEOUT, updater.check())
        .await
        .map_err(|_| "update check timed out".to_string())?
        .map_err(|error| error.to_string())?
    {
        Some(update) => update,
        None => {
            log::info!("application is already up to date");
            return Ok(false);
        }
    };
    if !trusted_download(&update.download_url) {
        return Err("update URL is not a trusted GitHub release".into());
    }
    log::info!("update available: {}", update.version);
    crate::startup::report(app, "downloading", None);
    update.timeout = Some(DOWNLOAD_TIMEOUT);
    let mut downloaded = 0_u64;
    let mut last_percent = None;
    let bytes = tokio::time::timeout(
        DOWNLOAD_TIMEOUT,
        update.download(
            |chunk, total| {
                downloaded = downloaded.saturating_add(chunk as u64);
                let progress = total
                    .filter(|total| *total > 0)
                    .map(|total| ((downloaded as f64 * 100.0 / total as f64).min(100.0)) as u8);
                if progress != last_percent {
                    last_percent = progress;
                    crate::startup::report(app, "downloading", progress.map(f64::from));
                }
            },
            || {},
        ),
    )
    .await
    .map_err(|_| "update download timed out".to_string())?
    .map_err(|error| error.to_string())?;
    // The plugin verifies the signed bytes before returning from download and again on install.
    crate::startup::report(app, "installing", None);
    update.install(bytes).map_err(|error| error.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{supports_updating, trusted_download};

    #[test]
    fn only_appimage_and_nsis_are_eligible() {
        assert!(supports_updating(true, false, false));
        assert!(!supports_updating(false, false, false));
        assert!(supports_updating(false, true, true));
        assert!(!supports_updating(false, false, true));
    }

    #[test]
    fn update_download_must_be_from_this_github_repository_over_https() {
        for (input, allowed) in [
            (
                "https://github.com/hidekimaesaka/katch/releases/download/v1.0.0/katch.AppImage",
                true,
            ),
            (
                "http://github.com/hidekimaesaka/katch/releases/download/v1.0.0/katch.AppImage",
                false,
            ),
            (
                "https://github.com.evil.test/hidekimaesaka/katch/releases/download/v1/file",
                false,
            ),
            (
                "https://github.com/other/katch/releases/download/v1/file",
                false,
            ),
            (
                "https://user@github.com/hidekimaesaka/katch/releases/download/v1/file",
                false,
            ),
        ] {
            assert_eq!(
                trusted_download(&url::Url::parse(input).unwrap()),
                allowed,
                "{input}"
            );
        }
    }
}
