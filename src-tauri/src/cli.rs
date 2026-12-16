//! Unified CLI & headless server entrypoint for `coding-tools-mcp`.

mod config_cmd;
mod daemon;
mod systemd_cmd;
mod upstream_cmd;
mod workspace_cmd;

#[cfg(test)]
mod tests;

/// Returns true when `arg` is an explicit CLI subcommand or help/version flag
/// (as opposed to desktop GUI flags like `--autostart`, `--lightweight`, or macOS `-psn_*`).
pub fn is_cli_subcommand(arg: &str) -> bool {
    matches!(
        arg,
        "mcp-stdio"
            | "serve"
            | "status"
            | "stop"
            | "reload"
            | "workspace"
            | "ws"
            | "upstream"
            | "config"
            | "service"
            | "help"
            | "-h"
            | "--help"
            | "version"
            | "-V"
            | "--version"
    )
}

pub fn print_usage() {
    println!(
        "\
Coding Tools MCP v{ver} — Local AI Workspace & Headless MCP Runtime

USAGE:
  coding-tools-mcp <COMMAND> [OPTIONS]

COMMANDS:
  serve                     Run headless daemon in foreground (Global MCP + optional tunnel)
    --port <PORT>           Override saved local listen port
    --allow-lan-mcp         Allow direct LAN client connections to /mcp
    --auto-root <DIR>       Register parent directory for auto-discovery of child .git repos

  status                    Show running daemon status, listen addresses, and workspace stats
  reload                    Hot-reload config and listen policy on the running daemon
  stop                      Gracefully stop the running headless daemon

  workspace list            List all registered and auto-discovered workspaces
  workspace add <DIR> [--name <NAME>]
                            Register a project directory as a workspace (idempotent)
  workspace remove <ID|NAME|DIR>
                            Remove a workspace and clean up its sessions
  workspace auto-root list | add <DIR> | remove <DIR>
                            Manage workspace auto-discovery root directories (e.g. ~/code)
  workspace scan            Scan all auto-roots and persist newly discovered .git repos

  config show               Show global MCP port, auth mode, and proxy config
  config set <KEY> <VALUE>  Update config key (port|auth|server-name|allow-local-noauth|
                            allow-lan-mcp|proxy-mode|proxy-url)

  upstream list | add | remove | enable | disable | mode | test | sync | tools | import
                            Manage aggregated upstream MCP servers (Stdio / Streamable HTTP / SSE)

  service install | uninstall | status | print
                            Manage Linux systemd --user background service

  mcp-stdio <http://127.0.0.1:<PORT>/mcp>
                            Start local MCP stdio-to-HTTP bridge",
        ver = env!("CARGO_PKG_VERSION")
    );
}

pub fn run_cli(args: &[String]) -> i32 {
    let Some(sub) = args.get(1).map(String::as_str) else {
        print_usage();
        return 0;
    };
    match sub {
        "mcp-stdio" => return crate::mcp::stdio_bridge::run_cli(&args[2..]),
        "-V" | "--version" | "version" => {
            println!("coding-tools-mcp {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        "-h" | "--help" | "help" => {
            print_usage();
            return 0;
        }
        _ => {}
    }

    let worker_threads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 4))
        .unwrap_or(2);
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(worker_threads)
        .max_blocking_threads(16)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("Failed to initialize Tokio async runtime: {err}");
            return 1;
        }
    };
    crate::async_rt::set(runtime.handle().clone());

    let rest = &args[2..];
    let outcome = runtime.block_on(async move {
        match sub {
            "serve" => daemon::cmd_serve(rest).await,
            "status" => daemon::cmd_status().await,
            "stop" => daemon::cmd_stop().await,
            "reload" => daemon::cmd_reload().await,
            "workspace" | "ws" => workspace_cmd::cmd_workspace(rest).await,
            "upstream" => upstream_cmd::cmd_upstream(rest).await,
            "config" => config_cmd::cmd_config(rest).await,
            "service" => systemd_cmd::cmd_service(rest),
            other => Err(format!(
                "Unknown subcommand `{other}`. Run `coding-tools-mcp --help` for usage."
            )),
        }
    });

    match outcome {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("Error: {err}");
            1
        }
    }
}
