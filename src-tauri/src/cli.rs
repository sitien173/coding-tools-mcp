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
  serve                     前台启动无 UI 守护进程（Global MCP + 可选隧道）
    --port <PORT>           指定本地监听端口（覆盖保存配置）
    --allow-lan-mcp         允许局域网客户端直连 /mcp
    --auto-root <DIR>       注册父目录自动发现（自动纳管其下一级 .git 仓库）

  status                    查看运行中的守护进程状态、监听地址与已纳管工作区统计
  reload                    通知运行中的守护进程热重载配置与监听策略
  stop                      优雅停止正在运行的后台无头守护进程

  workspace list            列出全部已注册及父目录自动发现的工作区
  workspace add <DIR> [--name <NAME>]
                            注册指定项目目录为工作区（幂等去重）
  workspace remove <ID|NAME|DIR>
                            移除指定工作区并清理其关联会话
  workspace auto-root list | add <DIR> | remove <DIR>
                            管理工作区自动发现父目录（例如 ~/code）
  workspace scan            立即扫描所有 auto-root 并将新 .git 仓库持久化入库

  config show               显示全局 MCP 端口、认证模式与代理配置
  config set <KEY> <VALUE>  修改配置项（port|auth|server-name|allow-local-noauth|
                            allow-lan-mcp|proxy-mode|proxy-url）

  upstream list | add | remove | enable | disable | mode | test | sync | tools | import
                            管理聚合的上游 MCP 服务（Stdio / Streamable HTTP / SSE）

  service install | uninstall | status | print
                            管理 Linux systemd --user 开机常驻后台服务

  mcp-stdio <http://127.0.0.1:<PORT>/mcp>
                            启动本地 MCP stdio-to-HTTP 桥接器",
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
            eprintln!("初始化 Tokio 异步运行时失败: {err}");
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
                "未知子命令 `{other}`。运行 `coding-tools-mcp --help` 查看完整用法。"
            )),
        }
    });

    match outcome {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("错误: {err}");
            1
        }
    }
}
