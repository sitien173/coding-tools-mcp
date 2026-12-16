use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const SYSTEMD_SERVICE_NAME: &str = "coding-tools-mcp.service";

fn is_root_user() -> bool {
    #[cfg(unix)]
    {
        unsafe { libc::geteuid() == 0 }
    }
    #[cfg(not(unix))]
    {
        false
    }
}

#[cfg(test)]
pub fn render_systemd_user_unit(exe_path: &Path) -> String {
    render_systemd_unit(exe_path, false)
}

pub fn render_systemd_unit(exe_path: &Path, system_scope: bool) -> String {
    let escaped = exe_path
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let wanted_by = if system_scope {
        "multi-user.target"
    } else {
        "default.target"
    };
    format!(
        "\
[Unit]
Description=Coding Tools MCP Headless Runtime
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=\"{escaped}\" serve
Restart=on-failure
RestartSec=3
Environment=RUST_BACKTRACE=1

[Install]
WantedBy={wanted_by}
"
    )
}

fn systemd_unit_path(system_scope: bool) -> Result<PathBuf, String> {
    if system_scope {
        return Ok(PathBuf::from("/etc/systemd/system").join(SYSTEMD_SERVICE_NAME));
    }
    let base = dirs::config_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join(".config")))
        .ok_or_else(|| "Failed to locate user ~/.config directory".to_string())?;
    Ok(base.join("systemd").join("user").join(SYSTEMD_SERVICE_NAME))
}

fn run_systemctl(system_scope: bool, args: &[&str]) -> std::io::Result<std::process::ExitStatus> {
    let mut cmd = Command::new("systemctl");
    if !system_scope {
        cmd.arg("--user");
    }
    cmd.args(args).status()
}

pub fn cmd_service(args: &[String]) -> Result<(), String> {
    let action = args.first().map(String::as_str).unwrap_or("status");
    let exe = std::env::current_exe()
        .map(|p| p.canonicalize().unwrap_or(p))
        .map_err(|e| format!("Failed to determine current executable path: {e}"))?;
    let system_scope = is_root_user();

    match action {
        "print" => {
            print!("{}", render_systemd_unit(&exe, system_scope));
            Ok(())
        }
        "install" => {
            if !cfg!(target_os = "linux") {
                return Err(
                    "`service install` is for Linux systemd only; on desktop systems, enable Launch at Login in Settings."
                        .into(),
                );
            }
            let unit_path = systemd_unit_path(system_scope)?;
            if let Some(parent) = unit_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create systemd directory: {e}"))?;
            }
            fs::write(&unit_path, render_systemd_unit(&exe, system_scope))
                .map_err(|e| format!("Failed to write {}: {e}", unit_path.display()))?;
            println!("Wrote service unit file: {}", unit_path.display());

            let reload = run_systemctl(system_scope, &["daemon-reload"]);
            let enable = run_systemctl(system_scope, &["enable", "--now", SYSTEMD_SERVICE_NAME]);
            match (reload, enable) {
                (Ok(r), Ok(e)) if r.success() && e.success() => {
                    if system_scope {
                        println!("Enabled and started system service `{SYSTEMD_SERVICE_NAME}`.");
                    } else {
                        println!("Enabled and started user service `{SYSTEMD_SERVICE_NAME}`.");
                        println!("Tip: to keep the service running after SSH logout, run `sudo loginctl enable-linger $USER`.");
                    }
                }
                _ => {
                    let flag = if system_scope { "" } else { " --user" };
                    println!(
                        "Service unit file generated. Run manually:\n  systemctl{flag} daemon-reload\n  systemctl{flag} enable --now {SYSTEMD_SERVICE_NAME}"
                    );
                }
            }
            Ok(())
        }
        "uninstall" | "remove" => {
            if cfg!(target_os = "linux") {
                let _ = run_systemctl(system_scope, &["disable", "--now", SYSTEMD_SERVICE_NAME]);
            }
            let unit_path = systemd_unit_path(system_scope)?;
            if unit_path.exists() {
                fs::remove_file(&unit_path)
                    .map_err(|e| format!("Failed to remove {}: {e}", unit_path.display()))?;
                if cfg!(target_os = "linux") {
                    let _ = run_systemctl(system_scope, &["daemon-reload"]);
                }
                println!("Removed service unit file: {}", unit_path.display());
            } else {
                println!("No installed systemd service unit file found.");
            }
            Ok(())
        }
        "status" => {
            let unit_path = systemd_unit_path(system_scope)?;
            println!(
                "Unit file: {} ({})",
                unit_path.display(),
                if unit_path.is_file() {
                    "installed"
                } else {
                    "not installed"
                }
            );
            if cfg!(target_os = "linux") {
                let mut cmd = Command::new("systemctl");
                if !system_scope {
                    cmd.arg("--user");
                }
                if let Ok(output) = cmd.args(["is-active", SYSTEMD_SERVICE_NAME]).output() {
                    println!(
                        "systemd status: {}",
                        String::from_utf8_lossy(&output.stdout).trim()
                    );
                }
            }
            Ok(())
        }
        other => Err(format!(
            "Unknown `service` action `{other}` (supported: install, uninstall, status, print)"
        )),
    }
}
