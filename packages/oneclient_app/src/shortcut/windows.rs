use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

use super::ShortcutRequest;
use crate::file_content::url_shortcut;
use crate::protocol;

pub const EXTENSION: &str = "url";

pub fn write(request: &ShortcutRequest, exe: &Path, path: &Path) -> Result<()> {
    if !protocol::is_registered() {
        bail!(
            "the {} :// handler is not registered on this machine",
            protocol::SCHEME
        );
    }

    let url = protocol::launch_url(&request.folder_name);
    let icon = request
        .icon
        .as_deref()
        .and_then(cluster_icon)
        .unwrap_or_else(|| exe.to_path_buf());
    std::fs::write(path, url_shortcut(&url, &icon))?;

    Ok(())
}

fn cluster_icon(source: &Path) -> Option<PathBuf> {
    let ico = super::square_icon(source, image::ImageFormat::Ico)?;
    let dest = source.with_extension("ico");
    std::fs::write(&dest, ico).ok()?;
    Some(dest)
}

const LAUNCHER_LINK: &str = "Murgi Client.lnk";
const FIRST_RUN_MARKER: &str = "windows-shortcuts-attempted-v1";

/// Run only after the launcher data directory is configured. The marker is
/// claimed before creating any links, so deliberately removed links stay gone.
pub fn spawn_first_launch_shortcuts() {
    let _ = std::thread::Builder::new()
        .name("murgi-shortcuts".into())
        .spawn(|| {
            let result = (|| -> Result<()> {
                let dir = oneclient_common::paths::data_dir()?;
                if !claim_first_run(dir)? {
                    return Ok(());
                }
                let exe = std::env::current_exe()?;
                if let Some(desktop) = desktop_dir() {
                    if let Err(error) = create_launcher_link(&exe, &desktop.join(LAUNCHER_LINK)) {
                        tracing::debug!(%error, "could not create desktop shortcut");
                    }
                }
                if let Some(programs) = start_menu_dir() {
                    if let Err(error) = create_launcher_link(&exe, &programs.join(LAUNCHER_LINK)) {
                        tracing::debug!(%error, "could not create Start Menu shortcut");
                    }
                }
                Ok(())
            })();
            if let Err(error) = result {
                tracing::debug!(%error, "first-run shortcut setup unavailable");
            }
        });
}

fn claim_first_run(dir: &Path) -> Result<bool> {
    use std::fs::OpenOptions;
    std::fs::create_dir_all(dir)?;
    match OpenOptions::new().write(true).create_new(true).open(dir.join(FIRST_RUN_MARKER)) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn desktop_dir() -> Option<PathBuf> {
    directories::UserDirs::new()
        .and_then(|dirs| dirs.desktop_dir().map(Path::to_path_buf))
        .or_else(|| std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join("Desktop")))
}

fn start_menu_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| {
        PathBuf::from(dir).join("Microsoft").join("Windows").join("Start Menu").join("Programs")
    })
}

/// Recreate the Desktop link on demand. Existing files are never overwritten.
pub fn create_desktop_shortcut() -> Result<PathBuf> {
    use anyhow::Context;
    let desktop = desktop_dir().context("could not locate the Desktop")?;
    let path = desktop.join(LAUNCHER_LINK);
    create_launcher_link(&std::env::current_exe()?, &path)?;
    Ok(path)
}

fn create_launcher_link(exe: &Path, path: &Path) -> Result<()> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use anyhow::Context;

    // Never replace an existing shortcut or a file the user put at that path.
    if path.exists() { return Ok(()); }
    let working_dir = exe.parent().context("launcher has no parent directory")?;
    let parent = path.parent().context("shortcut has no parent directory")?;
    std::fs::create_dir_all(parent)?;

    // Paths are passed in the environment, never interpolated into script code.
    // A hidden PowerShell process keeps COM setup off the UI thread and avoids
    // flashing a console window for this GUI application.
    const SCRIPT: &str = r#"$ErrorActionPreference = 'Stop'
        $s = (New-Object -ComObject WScript.Shell).CreateShortcut($env:MURGI_SHORTCUT_PATH)
        $s.TargetPath = $env:MURGI_SHORTCUT_EXE
        $s.WorkingDirectory = $env:MURGI_SHORTCUT_WORKDIR
        $s.IconLocation = $env:MURGI_SHORTCUT_EXE + ',0'
        $s.Save()"#;
    let system_root = std::env::var_os("SystemRoot").context("SystemRoot is unavailable")?;
    let powershell = PathBuf::from(system_root)
        .join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe");
    let status = Command::new(powershell)
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("MURGI_SHORTCUT_PATH", path)
        .env("MURGI_SHORTCUT_EXE", exe)
        .env("MURGI_SHORTCUT_WORKDIR", working_dir)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .status().context("could not start PowerShell")?;
    if !status.success() || !path.is_file() {
        bail!("could not create the shortcut");
    }
    Ok(())
}

#[cfg(test)]
mod launcher_shortcut_tests {
    use super::*;

    #[test]
    fn first_run_marker_is_claimed_once() {
        let dir = std::env::temp_dir().join(format!("murgi-shortcut-test-{}", uuid::Uuid::new_v4()));
        assert!(claim_first_run(&dir).unwrap());
        assert!(!claim_first_run(&dir).unwrap());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
