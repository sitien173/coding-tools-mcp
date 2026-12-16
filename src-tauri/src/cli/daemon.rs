use std::sync::Arc;

use tokio::sync::Notify;

use crate::app_state::AppState;
use crate::data::DataStore;
use crate::platform::local_ipc::{
    default_daemon_socket_path, send_daemon_request_at, LocalDaemonRequest, LocalDaemonResponse,
};
use crate::runtime::service::{
    remember_runtime_state_sync, spawn_gateway_maintenance, start_global_mcp, stop_global_mcp,
};
use crate::settings::AppSettings;
use crate::workspace::auto_discover::{add_auto_root, sync_auto_discovered_workspaces};

#[derive(Default)]
struct ServeOptions {
    port: Option<u16>,
    allow_lan_mcp: bool,
    auto_roots: Vec<String>,
}

fn parse_serve_options(args: &[String]) -> Result<ServeOptions, String> {
    let mut opts = ServeOptions::default();
    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--port" | "-p" => {
                let raw = args
                    .get(idx + 1)
                    .ok_or_else(|| "`--port` requires a port number (e.g. 28765)".to_string())?;
                let port: u16 = raw
                    .parse()
                    .map_err(|_| format!("Invalid port number: {raw}"))?;
                if port == 0 {
                    return Err("Port number cannot be 0".into());
                }
                opts.port = Some(port);
                idx += 2;
            }
            "--lan" | "--pair-pin" => {
                eprintln!(
                    "Warning: `{}` has been removed and will be ignored.",
                    args[idx]
                );
                idx += 1;
            }
            "--allow-lan-mcp" => {
                opts.allow_lan_mcp = true;
                idx += 1;
            }
            "--auto-root" => {
                let dir = args
                    .get(idx + 1)
                    .ok_or_else(|| "`--auto-root` requires a parent directory path".to_string())?;
                opts.auto_roots.push(dir.clone());
                idx += 2;
            }
            "-h" | "--help" => {
                super::print_usage();
                std::process::exit(0);
            }
            other => {
                return Err(format!("`serve` does not support argument `{other}`"));
            }
        }
    }
    Ok(opts)
}

pub async fn cmd_serve(args: &[String]) -> Result<(), String> {
    let opts = parse_serve_options(args)?;
    for root in &opts.auto_roots {
        add_auto_root(root).map_err(|e| e.to_string())?;
    }
    let _ = sync_auto_discovered_workspaces();

    let state = Arc::new(
        AppState::new().map_err(|e| format!("Failed to initialize application state: {e}"))?,
    );
    if opts.port.is_some() || opts.allow_lan_mcp {
        state
            .with_settings(|store| {
                let mut settings = store.settings();
                if let Some(port) = opts.port {
                    settings.global_gateway.local_port = port;
                }
                if opts.allow_lan_mcp {
                    settings.allow_lan_access = true;
                }
                store.update_settings(settings)
            })
            .map_err(|e| format!("Failed to save startup options: {e}"))?;
    }

    let shutdown_notify = Arc::new(Notify::new());
    #[cfg(unix)]
    let _ipc_guard = {
        let sock = default_daemon_socket_path()?;
        crate::platform::local_ipc::start_daemon_ipc_server(
            sock,
            Arc::clone(&state),
            Arc::clone(&shutdown_notify),
        )
        .await?
    };

    let status = start_global_mcp(&state)
        .await
        .map_err(|e| format!("Failed to start Global MCP: {e}"))?;
    let _ = remember_runtime_state_sync(&state, true);
    spawn_gateway_maintenance(state.gateway.clone());

    let settings = state
        .with_settings(|store| Ok(store.settings()))
        .unwrap_or_default();
    let workspaces = state
        .gateway
        .registry
        .descriptors()
        .map(|v| v.len())
        .unwrap_or(0);

    println!(
        "Coding Tools MCP v{} (Headless Daemon)",
        env!("CARGO_PKG_VERSION")
    );
    println!("  State      : {}", status.state);
    println!("  Local URL  : {}", status.local_endpoint);
    if !status.public_endpoint.is_empty() {
        println!("  Public URL : {}", status.public_endpoint);
    }
    println!(
        "  Auth Mode  : {} (local no-auth: {})",
        settings.global_mcp_auth_type,
        if settings.allow_local_noauth {
            "on"
        } else {
            "off"
        }
    );
    println!("  Workspaces : {workspaces}");

    wait_for_shutdown_signal(&shutdown_notify).await;
    println!("\nGracefully stopping Global MCP service...");
    let _ = stop_global_mcp(&state).await;
    Ok(())
}

async fn wait_for_shutdown_signal(shutdown_notify: &Notify) {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigterm = signal(SignalKind::terminate()).ok();
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = shutdown_notify.notified() => {}
            _ = async {
                match sigterm.as_mut() {
                    Some(s) => { let _ = s.recv().await; }
                    None => std::future::pending::<()>().await,
                }
            } => {}
        }
    }
    #[cfg(not(unix))]
    {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = shutdown_notify.notified() => {}
        }
    }
}

pub async fn try_send_daemon(req: &LocalDaemonRequest) -> Option<LocalDaemonResponse> {
    let sock = default_daemon_socket_path().ok()?;
    send_daemon_request_at(&sock, req).await.ok()
}

pub async fn cmd_status() -> Result<(), String> {
    if let Some(LocalDaemonResponse::Status { status }) =
        try_send_daemon(&LocalDaemonRequest::Status).await
    {
        println!(
            "Daemon     : running (PID {} · v{})",
            status.pid, status.version
        );
        println!("MCP State  : {}", status.overview.state);
        println!("Local URL  : {}", status.overview.local_endpoint);
        if !status.overview.public_endpoint.is_empty() {
            println!("Public URL : {}", status.overview.public_endpoint);
        }
        println!(
            "Workspaces : {} workspaces · {} active sessions",
            status.overview.workspace_count, status.overview.session_count
        );
        println!(
            "Upstream   : {} enabled servers ({} direct tools)",
            status.upstream_enabled_count, status.upstream_direct_tools_count
        );
        return Ok(());
    }

    let settings = AppSettings::load_or_default();
    let profiles = DataStore::read_file(|d| Ok(d.profiles.len())).unwrap_or(0);
    println!("Daemon     : stopped (run `coding-tools-mcp serve` to start)");
    println!(
        "Config Port: 127.0.0.1:{}",
        settings.global_gateway.local_port
    );
    println!("Auth Mode  : {}", settings.global_mcp_auth_type);
    println!(
        "Workspaces : {profiles} saved ({} auto-scan roots)",
        settings.workspace_auto_roots.len()
    );
    Ok(())
}

pub async fn cmd_stop() -> Result<(), String> {
    let sock = default_daemon_socket_path()?;
    match send_daemon_request_at(&sock, &LocalDaemonRequest::Stop).await? {
        LocalDaemonResponse::Ack { message } => {
            println!("{message}");
            Ok(())
        }
        LocalDaemonResponse::Error { message } => Err(message),
        _ => Ok(()),
    }
}

pub async fn cmd_reload() -> Result<(), String> {
    let sock = default_daemon_socket_path()?;
    match send_daemon_request_at(
        &sock,
        &LocalDaemonRequest::Reload {
            tunnel_changed: true,
        },
    )
    .await?
    {
        LocalDaemonResponse::Ack { message } => {
            println!("{message}");
            Ok(())
        }
        LocalDaemonResponse::Error { message } => Err(message),
        _ => Ok(()),
    }
}
