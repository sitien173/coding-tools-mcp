use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::sync::Arc;

use crate::data::DataStore;
use crate::mcp::stdio_bridge::gemini_stdio_bin_path;
use crate::platform::local_ipc::LocalDaemonRequest;
use crate::settings::AppSettings;
use crate::upstream_mcp::{
    apply_harness_takeovers, clamp_direct_tools_warning_threshold, default_backup_dir,
    ensure_local_stdio_bridge_ready, is_sensitive_key, list_takeover_backups_at,
    parse_mcp_servers_json, restore_takeover_backup_at, scan_local_mcp_clients,
    validate_and_normalize_server, ResolvedConnectMode, SelfLoopContext, TakeoverConnectMode,
    UpstreamExposeMode, UpstreamHub, UpstreamSecretPatch, UpstreamServerConfig,
    UpstreamTransportConfig, DEFAULT_CALL_TIMEOUT_SECS, DEFAULT_IDLE_TIMEOUT_SECS,
};

use super::daemon::try_send_daemon;

pub async fn cmd_upstream(args: &[String]) -> Result<(), String> {
    let Some(action) = args.first().map(String::as_str) else {
        print_upstream_help();
        return Ok(());
    };
    let rest = &args[1..];
    match action {
        "list" | "ls" => cmd_list(rest),
        "add" => cmd_add(rest).await,
        "remove" | "rm" | "delete" => cmd_remove(rest).await,
        "enable" => cmd_set_enabled(rest, true).await,
        "disable" => cmd_set_enabled(rest, false).await,
        "mode" => cmd_set_mode(rest).await,
        "config" => cmd_config(rest).await,
        "test" => cmd_test(rest).await,
        "sync" => cmd_sync(rest).await,
        "tools" => cmd_tools(rest).await,
        "import" => cmd_import(rest).await,
        "backups" => cmd_backups(),
        "restore" => cmd_restore(rest),
        "-h" | "--help" | "help" => {
            print_upstream_help();
            Ok(())
        }
        other => Err(format!(
            "Unknown upstream subcommand `{other}`. Run `coding-tools-mcp upstream --help` for usage."
        )),
    }
}

fn print_upstream_help() {
    println!(
        "\
Manage aggregated upstream MCP servers (Stdio / Streamable HTTP / Legacy SSE)

USAGE:
  coding-tools-mcp upstream list [--json]
  coding-tools-mcp upstream add <ALIAS> --stdio <CMD> [--args <ARG>...] [--cwd <DIR>]
                                [--env K=V] [--secret-env K=V] [--mode direct|proxy] [--name <NAME>]
  coding-tools-mcp upstream add <ALIAS> --http <URL> | --sse <URL> [--bearer <TOKEN>]
                                [--header K:V] [--secret-header K:V] [--use-proxy]
                                [--mode direct|proxy] [--name <NAME>]
  coding-tools-mcp upstream remove <ALIAS_OR_ID>
  coding-tools-mcp upstream enable <ALIAS_OR_ID>
  coding-tools-mcp upstream disable <ALIAS_OR_ID>
  coding-tools-mcp upstream mode <ALIAS_OR_ID> <direct|proxy>
  coding-tools-mcp upstream config [--per-server-proxy on|off] [--always-proxy on|off] [--direct-threshold <N>]
  coding-tools-mcp upstream test <ALIAS_OR_ID>
  coding-tools-mcp upstream sync [ALIAS_OR_ID]
  coding-tools-mcp upstream tools <ALIAS_OR_ID> [--enable <T> | --disable <T> | --pin <T> | --unpin <T>]
  coding-tools-mcp upstream import --scan [--yes] [--replace] [--connect-mode auto|http|stdio]
  coding-tools-mcp upstream import --file <PATH> | --stdin
  coding-tools-mcp upstream backups
  coding-tools-mcp upstream restore <BACKUP_ID>"
    );
}

fn cmd_list(args: &[String]) -> Result<(), String> {
    let as_json = args.iter().any(|a| a == "--json");
    let hub = UpstreamHub::new();
    let overview = hub.overview(None);

    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&overview)
                .map_err(|err| format!("Failed to serialize output: {err}"))?
        );
        return Ok(());
    }

    println!(
        "MCP Hub Status: {} (builtin {} + direct/pinned {} + per-server facade {} + global proxy {} = {} tools total · warning threshold {})",
        if overview.enabled {
            "enabled"
        } else {
            "disabled"
        },
        overview.builtin_tool_count,
        overview.direct_exposed_tool_count,
        overview.proxy_facade_tool_count,
        overview.proxy_meta_tool_count,
        overview.total_exposed_tool_count,
        if overview.direct_tools_warning_threshold == 0 {
            "disabled".to_string()
        } else {
            overview.direct_tools_warning_threshold.to_string()
        }
    );
    if overview.servers.is_empty() {
        println!("No upstream MCP servers configured yet. Use `coding-tools-mcp upstream add` or `upstream import --scan`.");
        return Ok(());
    }
    println!();
    println!(
        "{:<18} {:<15} {:<14} {:<8} {:<14} TARGET",
        "ALIAS", "TRANSPORT", "MODE", "ENABLED", "TOOLS"
    );
    for item in overview.servers {
        let cfg = &item.config;
        let mode_col =
            if cfg.expose_mode == UpstreamExposeMode::Proxy && item.pinned_direct_tool_count > 0 {
                format!("proxy({}pin)", item.pinned_direct_tool_count)
            } else {
                cfg.expose_mode.as_str().to_string()
            };
        let tools_col = if item.runtime.synced_at_ms.is_some() {
            if let Some(facade) = &item.facade_tool_name {
                format!(
                    "{}/{} · {}",
                    item.enabled_tool_count, item.total_tool_count, facade
                )
            } else {
                format!("{}/{}", item.enabled_tool_count, item.total_tool_count)
            }
        } else {
            "not synced".to_string()
        };
        println!(
            "{:<18} {:<15} {:<14} {:<8} {:<14} {}",
            cfg.alias,
            cfg.transport.kind_label(),
            mode_col,
            if cfg.enabled { "yes" } else { "no" },
            tools_col,
            cfg.transport.summary_target()
        );
    }
    Ok(())
}

struct ParsedAddArgs {
    stdio_cmd: Option<String>,
    stdio_args: Vec<String>,
    cwd: Option<String>,
    http_url: Option<String>,
    sse_url: Option<String>,
    bearer: Option<String>,
    use_proxy: bool,
    env_plain: BTreeMap<String, String>,
    env_secret: BTreeMap<String, String>,
    headers_plain: BTreeMap<String, String>,
    headers_secret: BTreeMap<String, String>,
    mode: UpstreamExposeMode,
    name: Option<String>,
    description: String,
}

fn parse_add_args(args: &[String]) -> Result<ParsedAddArgs, String> {
    let mut parsed = ParsedAddArgs {
        stdio_cmd: None,
        stdio_args: Vec::new(),
        cwd: None,
        http_url: None,
        sse_url: None,
        bearer: None,
        use_proxy: false,
        env_plain: BTreeMap::new(),
        env_secret: BTreeMap::new(),
        headers_plain: BTreeMap::new(),
        headers_secret: BTreeMap::new(),
        mode: UpstreamExposeMode::Direct,
        name: None,
        description: String::new(),
    };

    let mut idx = 1usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--stdio" => {
                parsed.stdio_cmd = Some(
                    args.get(idx + 1)
                        .ok_or("`--stdio` requires an executable command")?
                        .clone(),
                );
                idx += 2;
            }
            "--arg" => {
                // Single repeatable argument flag: preserves values starting with `--` (e.g. `--port`).
                parsed.stdio_args.push(
                    args.get(idx + 1)
                        .ok_or("`--arg` requires an argument value")?
                        .clone(),
                );
                idx += 2;
            }
            "--args" => {
                idx += 1;
                while idx < args.len() && !args[idx].starts_with("--") {
                    parsed.stdio_args.push(args[idx].clone());
                    idx += 1;
                }
            }
            "--" => {
                // Pass all remaining arguments verbatim to the Stdio child process.
                parsed.stdio_args.extend(args[idx + 1..].iter().cloned());
                break;
            }
            "--cwd" => {
                parsed.cwd = Some(
                    args.get(idx + 1)
                        .ok_or("`--cwd` requires a directory")?
                        .clone(),
                );
                idx += 2;
            }
            "--http" => {
                parsed.http_url = Some(args.get(idx + 1).ok_or("`--http` requires a URL")?.clone());
                idx += 2;
            }
            "--sse" => {
                parsed.sse_url = Some(args.get(idx + 1).ok_or("`--sse` requires a URL")?.clone());
                idx += 2;
            }
            "--bearer" => {
                parsed.bearer = Some(
                    args.get(idx + 1)
                        .ok_or("`--bearer` requires a token")?
                        .clone(),
                );
                idx += 2;
            }
            "--use-proxy" => {
                parsed.use_proxy = true;
                idx += 1;
            }
            "--env" | "--secret-env" => {
                let force_secret = args[idx] == "--secret-env";
                let flag = args[idx].as_str();
                let v = args
                    .get(idx + 1)
                    .ok_or_else(|| format!("`{flag}` requires KEY=VALUE format"))?;
                let (k, val) = v
                    .split_once('=')
                    .ok_or_else(|| format!("Invalid env entry `{v}`; expected KEY=VALUE"))?;
                if force_secret || is_sensitive_key(k) {
                    parsed
                        .env_secret
                        .insert(k.trim().to_string(), val.to_string());
                } else {
                    parsed
                        .env_plain
                        .insert(k.trim().to_string(), val.to_string());
                }
                idx += 2;
            }
            "--header" | "--secret-header" => {
                let force_secret = args[idx] == "--secret-header";
                let flag = args[idx].as_str();
                let v = args
                    .get(idx + 1)
                    .ok_or_else(|| format!("`{flag}` requires Key:Value format"))?;
                let (k, val) = v
                    .split_once(':')
                    .ok_or_else(|| format!("Invalid header `{v}`; expected Key:Value"))?;
                if force_secret || is_sensitive_key(k) {
                    parsed
                        .headers_secret
                        .insert(k.trim().to_string(), val.trim().to_string());
                } else {
                    parsed
                        .headers_plain
                        .insert(k.trim().to_string(), val.trim().to_string());
                }
                idx += 2;
            }
            "--mode" => {
                let v = args
                    .get(idx + 1)
                    .ok_or("`--mode` requires direct or proxy")?;
                parsed.mode = UpstreamExposeMode::parse_str(v)?;
                idx += 2;
            }
            "--name" => {
                parsed.name = Some(args.get(idx + 1).ok_or("`--name` requires a name")?.clone());
                idx += 2;
            }
            "--desc" | "--description" => {
                parsed.description = args
                    .get(idx + 1)
                    .ok_or("`--description` requires a description")?
                    .clone();
                idx += 2;
            }
            other => {
                return Err(format!(
                    "`upstream add` does not support argument `{other}`"
                ))
            }
        }
    }
    Ok(parsed)
}

async fn cmd_add(args: &[String]) -> Result<(), String> {
    let Some(alias_raw) = args.first().map(String::as_str) else {
        return Err("Missing <ALIAS>. Run `coding-tools-mcp upstream --help` for usage.".into());
    };
    if alias_raw == "-h" || alias_raw == "--help" {
        print_upstream_help();
        return Ok(());
    }

    let parsed = parse_add_args(args)?;
    let transport = match (parsed.stdio_cmd, parsed.http_url, parsed.sse_url) {
        (Some(command), None, None) => UpstreamTransportConfig::Stdio {
            command,
            args: parsed.stdio_args,
            cwd: parsed.cwd,
            env: parsed.env_plain,
            secret_env_keys: parsed.env_secret.keys().cloned().collect(),
        },
        (None, Some(url), None) => UpstreamTransportConfig::StreamableHttp {
            url,
            headers: parsed.headers_plain,
            secret_header_keys: parsed.headers_secret.keys().cloned().collect(),
            has_bearer_token: parsed.bearer.is_some(),
            use_proxy: parsed.use_proxy,
        },
        (None, None, Some(url)) => UpstreamTransportConfig::Sse {
            url,
            headers: parsed.headers_plain,
            secret_header_keys: parsed.headers_secret.keys().cloned().collect(),
            has_bearer_token: parsed.bearer.is_some(),
            use_proxy: parsed.use_proxy,
        },
        _ => {
            return Err(
                "Specify exactly one transport: `--stdio <CMD>`, `--http <URL>`, or `--sse <URL>`"
                    .into(),
            );
        }
    };

    let settings = AppSettings::load_or_default();
    let mut server = UpstreamServerConfig {
        id: String::new(),
        alias: alias_raw.to_string(),
        name: parsed.name.unwrap_or_else(|| alias_raw.to_string()),
        description: parsed.description,
        enabled: true,
        expose_mode: parsed.mode,
        transport,
        disabled_tools: Vec::new(),
        pinned_direct_tools: Vec::new(),
        call_timeout_secs: DEFAULT_CALL_TIMEOUT_SECS,
        idle_timeout_secs: DEFAULT_IDLE_TIMEOUT_SECS,
        source: "cli".into(),
    };

    validate_and_normalize_server(
        &mut server,
        &settings.upstream_mcp.servers,
        &SelfLoopContext::from_settings(&settings),
    )?;

    let patch = UpstreamSecretPatch {
        set_env_secrets: parsed.env_secret,
        set_header_secrets: parsed.headers_secret,
        bearer_token: parsed.bearer.map(Some),
        ..UpstreamSecretPatch::default()
    };

    let saved = DataStore::save_upstream_server_file(server, patch).map_err(|e| e.to_string())?;
    notify_daemon_upstream_reload().await;

    println!(
        "Added upstream MCP `{}` (id: {} · mode: {} · transport: {})",
        saved.alias,
        saved.id,
        saved.expose_mode.as_str(),
        saved.transport.kind_label()
    );
    println!(
        "Tip: run `coding-tools-mcp upstream test {}` to verify the connection and sync tools.",
        saved.alias
    );
    Ok(())
}

async fn cmd_remove(args: &[String]) -> Result<(), String> {
    let Some(target) = args.first().map(String::as_str) else {
        return Err("Specify the upstream alias or ID to remove".into());
    };
    let settings = AppSettings::load_or_default();
    let srv = find_server(&settings, target)?;
    DataStore::delete_upstream_server_file(&srv.id).map_err(|e| e.to_string())?;
    let hub = UpstreamHub::new();
    hub.disconnect_server(&srv.id, true).await;
    notify_daemon_upstream_reload().await;
    println!(
        "Removed upstream MCP `{}` ({}) and cleared associated credentials.",
        srv.alias, srv.id
    );
    Ok(())
}

async fn cmd_set_enabled(args: &[String], enabled: bool) -> Result<(), String> {
    let Some(target) = args.first().map(String::as_str) else {
        return Err("Specify an upstream alias or ID".into());
    };
    let settings = AppSettings::load_or_default();
    let mut srv = find_server(&settings, target)?;
    srv.enabled = enabled;
    DataStore::save_upstream_server_file(srv.clone(), UpstreamSecretPatch::default())
        .map_err(|e| e.to_string())?;
    notify_daemon_upstream_reload().await;
    println!(
        "{} upstream MCP `{}`.",
        if enabled { "Enabled" } else { "Disabled" },
        srv.alias
    );
    Ok(())
}

async fn cmd_set_mode(args: &[String]) -> Result<(), String> {
    let (Some(target), Some(raw_mode)) = (args.first(), args.get(1)) else {
        return Err("Usage: `coding-tools-mcp upstream mode <ALIAS_OR_ID> <direct|proxy>`".into());
    };
    let mode = UpstreamExposeMode::parse_str(raw_mode)?;
    let settings = AppSettings::load_or_default();
    let mut srv = find_server(&settings, target)?;
    srv.expose_mode = mode;
    DataStore::save_upstream_server_file(srv.clone(), UpstreamSecretPatch::default())
        .map_err(|e| e.to_string())?;
    notify_daemon_upstream_reload().await;
    println!(
        "Switched upstream MCP `{}` exposure mode to `{}`.",
        srv.alias,
        mode.as_str()
    );
    Ok(())
}

fn parse_on_off(raw: &str, flag: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "1" | "yes" => Ok(true),
        "off" | "false" | "0" | "no" => Ok(false),
        other => Err(format!(
            "`{flag}` does not support value `{other}` (expected on / off)"
        )),
    }
}

async fn cmd_config(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        let cfg = AppSettings::load_or_default().upstream_mcp;
        println!(
            "Global Hub        : {}",
            if cfg.enabled { "on" } else { "off" }
        );
        println!(
            "Per-Server Facade : {} (<alias>__mcp)",
            if cfg.expose_per_server_proxy_tools {
                "on"
            } else {
                "off"
            }
        );
        println!(
            "Always Proxy Tools: {}",
            if cfg.always_expose_proxy_tools {
                "on"
            } else {
                "off"
            }
        );
        println!(
            "Direct Threshold  : {}",
            if cfg.direct_tools_warning_threshold == 0 {
                "0 (disabled)".to_string()
            } else {
                cfg.direct_tools_warning_threshold.to_string()
            }
        );
        return Ok(());
    }

    let mut enabled = None;
    let mut per_server_proxy = None;
    let mut always_proxy = None;
    let mut direct_threshold = None;
    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--enabled" => {
                let v = args.get(idx + 1).ok_or("`--enabled` requires on or off")?;
                enabled = Some(parse_on_off(v, "--enabled")?);
                idx += 2;
            }
            "--per-server-proxy" => {
                let v = args
                    .get(idx + 1)
                    .ok_or("`--per-server-proxy` requires on or off")?;
                per_server_proxy = Some(parse_on_off(v, "--per-server-proxy")?);
                idx += 2;
            }
            "--always-proxy" => {
                let v = args
                    .get(idx + 1)
                    .ok_or("`--always-proxy` requires on or off")?;
                always_proxy = Some(parse_on_off(v, "--always-proxy")?);
                idx += 2;
            }
            "--direct-threshold" => {
                let v = args
                    .get(idx + 1)
                    .ok_or("`--direct-threshold` requires an integer (0=disabled, or 5..=200)")?;
                let parsed = v.trim().parse::<usize>().map_err(|_| {
                    format!("Invalid threshold `{v}`; provide an integer (0 or 5..=200)")
                })?;
                direct_threshold = Some(clamp_direct_tools_warning_threshold(parsed));
                idx += 2;
            }
            other => {
                return Err(format!(
                    "`upstream config` does not support argument `{other}`"
                ))
            }
        }
    }

    let updated = DataStore::set_upstream_global_settings_file(
        enabled,
        always_proxy,
        per_server_proxy,
        direct_threshold,
    )
    .map_err(|e| e.to_string())?;
    notify_daemon_upstream_reload().await;
    println!(
        "Updated global MCP Hub config (per-server facade: {} · always proxy: {} · direct threshold: {}).",
        if updated.expose_per_server_proxy_tools {
            "on"
        } else {
            "off"
        },
        if updated.always_expose_proxy_tools {
            "on"
        } else {
            "off"
        },
        updated.direct_tools_warning_threshold
    );
    Ok(())
}

fn maybe_print_large_direct_hint(alias: &str, tool_count: usize, settings: &AppSettings) {
    let threshold =
        clamp_direct_tools_warning_threshold(settings.upstream_mcp.direct_tools_warning_threshold);
    if threshold == 0 || tool_count <= threshold {
        return;
    }
    let is_direct = settings
        .upstream_mcp
        .servers
        .iter()
        .find(|s| s.alias.eq_ignore_ascii_case(alias))
        .is_some_and(|s| s.expose_mode == UpstreamExposeMode::Direct);
    if is_direct {
        println!(
            "Tip: `{alias}` has {tool_count} tools (above direct warning threshold {threshold}). Run `coding-tools-mcp upstream mode {alias} proxy` to switch to proxy mode (exposing `{alias}__mcp`) and pin frequent tools with `upstream tools {alias} --pin <TOOL>`."
        );
    }
}

async fn cmd_test(args: &[String]) -> Result<(), String> {
    let Some(target) = args.first().map(String::as_str) else {
        return Err("Specify the upstream alias or ID to test".into());
    };
    let settings = AppSettings::load_or_default();
    let hub = UpstreamHub::new();
    let res = hub.test_and_sync_server(target, Some(&settings)).await;
    hub.shutdown_all().await;
    if res.ok {
        notify_daemon_upstream_reload().await;
        println!(
            "Connected ✓  {} ({}) · {} ms · protocol {} · {} tool(s) discovered",
            res.alias,
            if res.server_name.is_empty() {
                "upstream"
            } else {
                res.server_name.as_str()
            },
            res.latency_ms,
            res.protocol_version,
            res.tool_count
        );
        maybe_print_large_direct_hint(&res.alias, res.tool_count, &settings);
        Ok(())
    } else {
        let err = res.error.unwrap_or_else(|| "Unknown error".into());
        if !res.stderr_tail.is_empty() {
            eprintln!("Recent stderr output:");
            for line in res.stderr_tail.iter().rev().take(6).rev() {
                eprintln!("  {line}");
            }
        }
        Err(format!("Failed to test upstream MCP `{target}`: {err}"))
    }
}

async fn cmd_sync(args: &[String]) -> Result<(), String> {
    let settings = AppSettings::load_or_default();
    let hub = Arc::new(UpstreamHub::new());
    let targets: Vec<UpstreamServerConfig> = if let Some(target) = args.first() {
        vec![find_server(&settings, target)?]
    } else {
        settings
            .upstream_mcp
            .servers
            .iter()
            .filter(|s| s.enabled)
            .cloned()
            .collect()
    };
    if targets.is_empty() {
        println!("No enabled upstream MCP servers to sync.");
        return Ok(());
    }
    let mut failed = 0usize;
    let mut large_direct = Vec::new();
    for srv in targets {
        let res = hub.test_and_sync_server(&srv.id, Some(&settings)).await;
        if res.ok {
            println!(
                "  ✓ {:<18} {} tool(s) ({} ms)",
                res.alias, res.tool_count, res.latency_ms
            );
            large_direct.push((res.alias, res.tool_count));
        } else {
            failed += 1;
            println!(
                "  ✗ {:<18} failed: {}",
                res.alias,
                res.error.unwrap_or_else(|| "Unknown error".into())
            );
        }
    }
    hub.shutdown_all().await;
    notify_daemon_upstream_reload().await;
    for (alias, count) in large_direct {
        maybe_print_large_direct_hint(&alias, count, &settings);
    }
    if failed > 0 {
        Err(format!(
            "Sync finished with {failed} failed upstream server(s)"
        ))
    } else {
        Ok(())
    }
}

async fn cmd_tools(args: &[String]) -> Result<(), String> {
    let Some(target) = args.first().map(String::as_str) else {
        return Err(
            "Usage: `coding-tools-mcp upstream tools <ALIAS_OR_ID> [--enable <T> | --disable <T> | --pin <T> | --unpin <T>]`"
                .into(),
        );
    };
    let settings = AppSettings::load_or_default();
    let mut srv = find_server(&settings, target)?;

    let mut enable_list = Vec::new();
    let mut disable_list = Vec::new();
    let mut pin_list = Vec::new();
    let mut unpin_list = Vec::new();
    let mut idx = 1usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--enable" => {
                let t = args.get(idx + 1).ok_or("`--enable` requires a tool name")?;
                enable_list.push(t.clone());
                idx += 2;
            }
            "--disable" => {
                let t = args
                    .get(idx + 1)
                    .ok_or("`--disable` requires a tool name")?;
                disable_list.push(t.clone());
                idx += 2;
            }
            "--pin" => {
                let t = args.get(idx + 1).ok_or("`--pin` requires a tool name")?;
                pin_list.push(t.clone());
                idx += 2;
            }
            "--unpin" => {
                let t = args.get(idx + 1).ok_or("`--unpin` requires a tool name")?;
                unpin_list.push(t.clone());
                idx += 2;
            }
            other => {
                return Err(format!(
                    "`upstream tools` does not support argument `{other}`"
                ))
            }
        }
    }

    if !enable_list.is_empty()
        || !disable_list.is_empty()
        || !pin_list.is_empty()
        || !unpin_list.is_empty()
    {
        for t in &enable_list {
            srv.disabled_tools.retain(|d| d != t);
        }
        for t in &disable_list {
            if !srv.disabled_tools.iter().any(|d| d == t) {
                srv.disabled_tools.push(t.clone());
            }
            srv.pinned_direct_tools.retain(|p| p != t);
        }
        for t in &pin_list {
            srv.disabled_tools.retain(|d| d != t);
            if !srv.pinned_direct_tools.iter().any(|p| p == t) {
                srv.pinned_direct_tools.push(t.clone());
            }
        }
        for t in &unpin_list {
            srv.pinned_direct_tools.retain(|p| p != t);
        }
        DataStore::save_upstream_server_file(srv.clone(), UpstreamSecretPatch::default())
            .map_err(|e| e.to_string())?;
        notify_daemon_upstream_reload().await;
        println!(
            "Updated tool filters and pinned tools for `{}` ({} disabled · {} pinned direct).",
            srv.alias,
            srv.disabled_tools.len(),
            srv.pinned_direct_tools.len()
        );
        return Ok(());
    }

    let hub = UpstreamHub::new();
    let overview = hub.overview(None);
    let Some(item) = overview.servers.into_iter().find(|s| s.config.id == srv.id) else {
        return Err(format!("Upstream server not found: `{target}`"));
    };
    if item.tools.is_empty() {
        println!(
            "Upstream `{}` has no cached tool list yet. Run `coding-tools-mcp upstream test {}` first.",
            srv.alias, srv.alias
        );
        return Ok(());
    }
    println!(
        "{:<8} {:<34} {:<34} DESCRIPTION",
        "EXPOSE", "ORIGINAL TOOL", "EXPOSED NAME"
    );
    for tool in item.tools {
        let expose_col = if tool.disabled {
            "off"
        } else if srv.expose_mode == UpstreamExposeMode::Direct {
            "direct"
        } else if tool.pinned_direct {
            "pinned"
        } else {
            "proxy"
        };
        let desc = crate::util::text::truncate_utf8(tool.description.trim(), 56);
        println!(
            "{:<8} {:<34} {:<34} {}",
            expose_col, tool.original_name, tool.exposed_name, desc
        );
    }
    Ok(())
}

struct ImportCliOptions {
    scan: bool,
    yes: bool,
    replace: bool,
    connect_mode: TakeoverConnectMode,
    file_path: Option<String>,
    from_stdin: bool,
}

fn parse_import_args(args: &[String]) -> Result<ImportCliOptions, String> {
    let mut opts = ImportCliOptions {
        scan: false,
        yes: false,
        replace: false,
        connect_mode: TakeoverConnectMode::Auto,
        file_path: None,
        from_stdin: false,
    };
    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--scan" => {
                opts.scan = true;
                idx += 1;
            }
            "--yes" | "-y" => {
                opts.yes = true;
                idx += 1;
            }
            "--replace" => {
                opts.replace = true;
                idx += 1;
            }
            "--connect-mode" => {
                let raw = args
                    .get(idx + 1)
                    .ok_or("`--connect-mode` requires auto, http, or stdio")?;
                opts.connect_mode = TakeoverConnectMode::parse_str(raw)?;
                idx += 2;
            }
            "--file" | "-f" => {
                let p = args
                    .get(idx + 1)
                    .ok_or("`--file` requires a JSON file path")?;
                opts.file_path = Some(p.clone());
                idx += 2;
            }
            "--stdin" => {
                opts.from_stdin = true;
                idx += 1;
            }
            other => {
                return Err(format!(
                    "`upstream import` does not support argument `{other}`"
                ))
            }
        }
    }
    Ok(opts)
}

fn load_import_candidates(
    opts: &ImportCliOptions,
    existing_aliases: &HashSet<String>,
    loop_ctx: &SelfLoopContext,
) -> Result<Vec<crate::upstream_mcp::ImportedUpstreamCandidate>, String> {
    if opts.scan {
        Ok(scan_local_mcp_clients(existing_aliases, loop_ctx))
    } else if let Some(path) = opts.file_path.as_deref() {
        let raw = std::fs::read_to_string(path)
            .map_err(|err| format!("Failed to read `{path}`: {err}"))?;
        parse_mcp_servers_json(&raw, "json", "JSON File", path, existing_aliases, loop_ctx)
    } else if opts.from_stdin {
        let mut raw = String::new();
        std::io::stdin()
            .read_to_string(&mut raw)
            .map_err(|err| format!("Failed to read stdin: {err}"))?;
        parse_mcp_servers_json(&raw, "json", "STDIN", "", existing_aliases, loop_ctx)
    } else {
        Err("Specify `--scan`, `--file <PATH>`, or `--stdin`".into())
    }
}

fn print_scan_preview(candidates: &[crate::upstream_mcp::ImportedUpstreamCandidate]) {
    println!(
        "Found {} candidate upstream MCP server(s) (pass `--yes` to import, or `--yes --replace` to aggregate and replace client configs):",
        candidates.len()
    );
    for item in candidates {
        let note = if let Some(reason) = &item.blocked_reason {
            format!(" [blocked: {reason}]")
        } else if item.already_exists_alias {
            format!(" [alias conflict -> suggested: {}]", item.suggested_alias)
        } else {
            String::new()
        };
        println!(
            "  - {:<18} ({:<14} · {:<14}) {}{}",
            item.suggested_alias, item.source_label, item.transport_kind, item.summary_target, note
        );
    }
}

fn apply_cli_takeovers(
    imported_by_client: &BTreeMap<String, Vec<String>>,
    connect_mode: TakeoverConnectMode,
) -> Result<(), String> {
    let home = dirs::home_dir().ok_or("Failed to locate user home directory")?;
    let backup_dir = default_backup_dir().map_err(|e| e.to_string())?;
    let latest_settings = AppSettings::load_or_default();
    let needs_stdio = imported_by_client.keys().any(|client| {
        let (eff, _) = crate::upstream_mcp::takeover::resolve_client_connect_mode(
            client,
            connect_mode,
            &latest_settings,
        );
        eff == ResolvedConnectMode::Stdio
    });
    let stdio_bin = if needs_stdio {
        ensure_local_stdio_bridge_ready(&latest_settings)?
    } else {
        gemini_stdio_bin_path()?
    };
    let (applied, errs) = apply_harness_takeovers(
        &home,
        &backup_dir,
        imported_by_client,
        connect_mode,
        &latest_settings,
        &stdio_bin,
    );
    for item in &applied {
        println!(
            "  ✓ Replaced {} ({}) · removed {} · injected `{}` ({}) · backup ID: {}",
            item.source_label,
            item.display_path,
            item.removed_keys.len(),
            item.injected_key,
            item.effective_mode.as_str(),
            item.backup_id
        );
    }
    for err in &errs {
        eprintln!("  ✗ Replace failed: {err}");
    }
    if !applied.is_empty() {
        println!(
            "Tip: restore the original config anytime with `coding-tools-mcp upstream restore <BACKUP_ID>`."
        );
    }
    Ok(())
}

async fn cmd_import(args: &[String]) -> Result<(), String> {
    let opts = parse_import_args(args)?;
    let settings = AppSettings::load_or_default();
    let existing_aliases: HashSet<String> = settings
        .upstream_mcp
        .servers
        .iter()
        .map(|s| s.alias.to_ascii_lowercase())
        .collect();
    let loop_ctx = SelfLoopContext::from_settings(&settings);
    let candidates = load_import_candidates(&opts, &existing_aliases, &loop_ctx)?;

    if candidates.is_empty() {
        println!("No importable upstream MCP configurations found.");
        return Ok(());
    }
    if opts.scan && !opts.yes {
        print_scan_preview(&candidates);
        return Ok(());
    }

    let mut imported = 0usize;
    let mut skipped = 0usize;
    let mut imported_by_client: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current_servers = settings.upstream_mcp.servers.clone();
    for mut item in candidates {
        if let Some(reason) = item.blocked_reason {
            eprintln!("  Skipped `{}`: {reason}", item.original_key);
            skipped += 1;
            continue;
        }
        if let Err(err) =
            validate_and_normalize_server(&mut item.config, &current_servers, &loop_ctx)
        {
            eprintln!("  Skipped `{}`: {err}", item.original_key);
            skipped += 1;
            continue;
        }
        let source_client = item.source_client.clone();
        let original_key = item.original_key.clone();
        let saved = DataStore::save_upstream_server_file(item.config, item.secret_patch)
            .map_err(|e| e.to_string())?;
        println!(
            "  ✓ Imported `{}` ({})",
            saved.alias,
            saved.transport.kind_label()
        );
        imported_by_client
            .entry(source_client)
            .or_default()
            .push(original_key);
        current_servers.push(saved);
        imported += 1;
    }

    if imported > 0 {
        notify_daemon_upstream_reload().await;
    }
    println!("Import complete: {imported} imported, {skipped} skipped.");

    if opts.scan && opts.replace && !imported_by_client.is_empty() {
        apply_cli_takeovers(&imported_by_client, opts.connect_mode)?;
    }
    Ok(())
}

fn cmd_backups() -> Result<(), String> {
    let backup_dir = default_backup_dir().map_err(|e| e.to_string())?;
    let records = list_takeover_backups_at(&backup_dir);
    if records.is_empty() {
        println!("No client takeover backup records yet.");
        return Ok(());
    }
    println!(
        "{:<28} {:<15} {:<8} {:<10} FILE",
        "BACKUP ID", "CLIENT", "MODE", "STATUS"
    );
    for rec in records {
        let status = if rec.restored_at_ms.is_some() {
            "restored"
        } else {
            "restorable"
        };
        println!(
            "{:<28} {:<15} {:<8} {:<10} {} (removed: {})",
            rec.id,
            rec.source_label,
            rec.connect_mode,
            status,
            rec.display_path,
            rec.removed_keys.join(", ")
        );
    }
    Ok(())
}

fn cmd_restore(args: &[String]) -> Result<(), String> {
    let Some(backup_id) = args.first().map(String::as_str) else {
        return Err(
            "Specify a <BACKUP_ID> to restore (run `coding-tools-mcp upstream backups` to list)"
                .into(),
        );
    };
    let home = dirs::home_dir().ok_or("Failed to locate user home directory")?;
    let backup_dir = default_backup_dir().map_err(|e| e.to_string())?;
    let restored = restore_takeover_backup_at(&home, &backup_dir, backup_id)?;
    println!(
        "Restored {} ({}) to its pre-takeover config (backup ID: {}).",
        restored.source_label, restored.display_path, restored.id
    );
    Ok(())
}

fn find_server(settings: &AppSettings, key: &str) -> Result<UpstreamServerConfig, String> {
    settings
        .upstream_mcp
        .servers
        .iter()
        .find(|s| s.alias.eq_ignore_ascii_case(key) || s.id == key)
        .cloned()
        .ok_or_else(|| {
            format!(
                "Upstream MCP `{key}` not found (run `coding-tools-mcp upstream list` to inspect)"
            )
        })
}

async fn notify_daemon_upstream_reload() {
    let _ = try_send_daemon(&LocalDaemonRequest::ReloadUpstream).await;
}
