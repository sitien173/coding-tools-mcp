use crate::data::DataStore;
use crate::mcp::gateway::WorkspaceRegistry;
use crate::platform::local_ipc::LocalDaemonRequest;
use crate::workspace::auto_discover::{
    add_auto_root, add_workspace_by_path, remove_auto_root, remove_workspace_by_target,
    sync_auto_discovered_workspaces,
};

use super::daemon::try_send_daemon;

pub async fn cmd_workspace(args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("list");
    match sub {
        "list" | "ls" => {
            let persisted_ids: std::collections::HashSet<String> =
                DataStore::read_file(|d| Ok(d.profiles.iter().map(|p| p.id.clone()).collect()))
                    .unwrap_or_default();
            let all = WorkspaceRegistry::default().list()?;
            if all.is_empty() {
                println!("No workspaces registered yet. Use `coding-tools-mcp workspace add <dir>` or `workspace auto-root add <parent-dir>`.");
                return Ok(());
            }
            println!("Found {} available workspace(s):", all.len());
            for item in all {
                let source = if persisted_ids.contains(&item.id) {
                    "registered"
                } else {
                    "auto-discovered"
                };
                println!(
                    "  - {}  [{}]  {}  ({})",
                    item.id, source, item.name, item.path
                );
            }
            Ok(())
        }
        "add" => {
            let Some(path) = args.get(1) else {
                return Err("Usage: coding-tools-mcp workspace add <dir> [--name <name>]".into());
            };
            let mut custom_name: Option<&str> = None;
            let mut idx = 2;
            while idx < args.len() {
                match args[idx].as_str() {
                    "--name" | "-n" => {
                        let val = args
                            .get(idx + 1)
                            .ok_or_else(|| "`--name` requires a workspace display name".to_string())?;
                        custom_name = Some(val.as_str());
                        idx += 2;
                    }
                    other => return Err(format!("`workspace add` does not support argument `{other}`")),
                }
            }
            let (profile, created) =
                add_workspace_by_path(path, custom_name).map_err(|e| e.to_string())?;
            let _ = try_send_daemon(&LocalDaemonRequest::Reload {
                tunnel_changed: false,
            })
            .await;
            if created {
                println!(
                    "Added workspace `{}` (ID: {}) -> {}",
                    profile.name, profile.id, profile.path
                );
            } else {
                println!(
                    "Workspace already exists `{}` (ID: {}) -> {}",
                    profile.name, profile.id, profile.path
                );
            }
            Ok(())
        }
        "remove" | "rm" | "delete" => {
            let Some(target) = args.get(1) else {
                return Err("Usage: coding-tools-mcp workspace remove <id|name|dir-path>".into());
            };
            let removed = remove_workspace_by_target(target).map_err(|e| e.to_string())?;
            let _ = try_send_daemon(&LocalDaemonRequest::Reload {
                tunnel_changed: false,
            })
            .await;
            println!("Removed workspace `{}` (ID: {})", removed.name, removed.id);
            Ok(())
        }
        "scan" => {
            let report = sync_auto_discovered_workspaces().map_err(|e| e.to_string())?;
            println!(
                "Scan complete: persisted {} new workspace(s), {} total.",
                report.added.len(),
                report.total_workspaces
            );
            for item in report.added {
                println!("  + {} ({}) -> {}", item.name, item.id, item.path);
            }
            Ok(())
        }
        "auto-root" | "roots" => cmd_auto_root(&args[1..]).await,
        other => Err(format!(
            "Unknown `workspace` subcommand `{other}` (supported: list, add, remove, scan, auto-root)"
        )),
    }
}

async fn cmd_auto_root(args: &[String]) -> Result<(), String> {
    let action = args.first().map(String::as_str).unwrap_or("list");
    match action {
        "list" | "ls" => {
            let roots = DataStore::read_file(|d| Ok(d.workspace_auto_roots.clone()))
                .map_err(|e| e.to_string())?;
            if roots.is_empty() {
                println!("No auto-discovery roots configured. Use `coding-tools-mcp workspace auto-root add ~/code`.");
            } else {
                println!("Configured {} auto-discovery root(s):", roots.len());
                for root in roots {
                    println!("  - {root}");
                }
            }
            Ok(())
        }
        "add" => {
            let Some(dir) = args.get(1) else {
                return Err("Usage: coding-tools-mcp workspace auto-root add <parent-dir>".into());
            };
            let (canon, report) = add_auto_root(dir).map_err(|e| e.to_string())?;
            let _ = try_send_daemon(&LocalDaemonRequest::Reload {
                tunnel_changed: false,
            })
            .await;
            println!(
                "Registered auto-discovery root `{canon}` (added {} .git repo(s), {} total workspace(s))",
                report.added.len(),
                report.total_workspaces
            );
            Ok(())
        }
        "remove" | "rm" => {
            let Some(dir) = args.get(1) else {
                return Err(
                    "Usage: coding-tools-mcp workspace auto-root remove <parent-dir>".into(),
                );
            };
            let removed = remove_auto_root(dir).map_err(|e| e.to_string())?;
            if removed {
                println!("Removed auto-discovery root `{dir}`");
            } else {
                println!("No matching auto-discovery root found: `{dir}`");
            }
            Ok(())
        }
        other => Err(format!(
            "Unknown `workspace auto-root` action `{other}` (supported: list, add, remove)"
        )),
    }
}
