use super::*;

/// Local desktop action only. No command string or filesystem scope is accepted
/// from the caller, and this action is not exposed in the MCP tool registry.
#[tauri::command]
pub async fn open_workspace_terminal(
    state: State<'_, AppState>,
    workspace_id: String,
) -> AppResult<()> {
    let root = state.workspace_path(&workspace_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let root = root.canonicalize()?;
        if !root.is_dir() {
            return Err(AppError::Message(
                "Workspace directory does not exist".into(),
            ));
        }
        launch_terminal(&root)
    })
    .await
    .map_err(|err| AppError::Message(format!("Failed to open terminal: {err}")))?
}

fn launch_terminal(root: &std::path::Path) -> AppResult<()> {
    use std::process::Command;
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("/usr/bin/open")
            .args(["-a", "Terminal"])
            .arg(root)
            .status()?;
        if !status.success() {
            return Err(AppError::Message("Unable to open system terminal".into()));
        }
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        if let Ok(wt) = which::which("wt.exe") {
            if Command::new(wt).arg("-d").arg(root).spawn().is_ok() {
                return Ok(());
            }
        }
        // No interpolation into shell syntax; pass the working directory via
        // the native process API and request a visible console window.
        let system_root = std::env::var_os("SystemRoot")
            .ok_or_else(|| AppError::Message("Windows system directory not found".into()))?;
        Command::new(PathBuf::from(system_root).join("System32/cmd.exe"))
            .current_dir(root)
            .creation_flags(0x00000010)
            .spawn()?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        for (name, flag) in [
            ("gnome-terminal", Some("--working-directory")),
            ("konsole", Some("--workdir")),
            ("xfce4-terminal", Some("--working-directory")),
            ("x-terminal-emulator", None),
            ("xterm", None),
        ] {
            if let Ok(executable) = which::which(name) {
                let mut command = Command::new(executable);
                command.current_dir(root);
                if let Some(flag) = flag {
                    command.arg(flag).arg(root);
                }
                if command.spawn().is_ok() {
                    return Ok(());
                }
            }
        }
        Err(AppError::Message(
            "No supported desktop terminal found".into(),
        ))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    Err(AppError::Message(
        "Opening a desktop terminal is not supported on this platform".into(),
    ))
}
