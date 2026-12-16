use crate::data::DataStore;
use crate::platform::local_ipc::LocalDaemonRequest;
use crate::settings::AppSettings;

use super::daemon::try_send_daemon;

pub async fn cmd_config(args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("show");
    match sub {
        "show" | "list" => {
            let s = AppSettings::load_or_default();
            println!("port               = {}", s.global_gateway.local_port);
            println!("auth               = {}", s.global_mcp_auth_type);
            println!(
                "server-name        = {}",
                crate::settings::resolved_mcp_server_name(&s.global_mcp_server_name)
            );
            println!("allow-local-noauth = {}", s.allow_local_noauth);
            println!("allow-lan-mcp      = {}", s.allow_lan_access);
            println!("proxy-mode         = {}", s.proxy.mode);
            println!("proxy-url          = {}", s.proxy.url);
            Ok(())
        }
        "set" => {
            let (Some(key), Some(val)) = (args.get(1), args.get(2)) else {
                return Err("Usage: coding-tools-mcp config set <KEY> <VALUE>".into());
            };
            apply_config_kv(key, val)?;
            let _ = try_send_daemon(&LocalDaemonRequest::Reload {
                tunnel_changed: false,
            })
            .await;
            println!("Updated config `{key}` = `{val}`");
            Ok(())
        }
        other => Err(format!(
            "Unknown `config` subcommand `{other}` (supported: show, set)"
        )),
    }
}

fn parse_bool_flag(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "on" | "yes" => Ok(true),
        "false" | "0" | "off" | "no" => Ok(false),
        _ => Err(format!(
            "Invalid boolean value `{raw}`; expected true or false"
        )),
    }
}

fn apply_config_kv(key: &str, val: &str) -> Result<(), String> {
    match key {
        "port" => {
            let port: u16 = val
                .parse()
                .map_err(|_| format!("Invalid port number: {val}"))?;
            if port == 0 {
                return Err("Port number cannot be 0".into());
            }
            DataStore::update_file(|d| {
                d.global_gateway.local_port = port;
                Ok(())
            })
            .map_err(|e| e.to_string())
        }
        "auth" => {
            if !matches!(val, "oauth" | "bearer" | "noauth") {
                return Err("`auth` only supports oauth, bearer, or noauth".into());
            }
            DataStore::update_file(|d| {
                d.global_mcp_auth_type = val.to_string();
                Ok(())
            })
            .map_err(|e| e.to_string())
        }
        "server-name" => DataStore::update_file(|d| {
            d.global_mcp_server_name = val.trim().to_string();
            Ok(())
        })
        .map_err(|e| e.to_string()),
        "allow-local-noauth" => {
            let flag = parse_bool_flag(val)?;
            DataStore::update_file(|d| {
                d.allow_local_noauth = flag;
                Ok(())
            })
            .map_err(|e| e.to_string())
        }
        "allow-lan-mcp" => {
            let flag = parse_bool_flag(val)?;
            DataStore::update_file(|d| {
                d.allow_lan_access = flag;
                Ok(())
            })
            .map_err(|e| e.to_string())
        }
        "proxy-mode" => {
            if !matches!(val, "none" | "system" | "manual") {
                return Err("`proxy-mode` only supports none, system, or manual".into());
            }
            DataStore::update_file(|d| {
                d.proxy.mode = val.to_string();
                Ok(())
            })
            .map_err(|e| e.to_string())
        }
        "proxy-url" => DataStore::update_file(|d| {
            d.proxy.url = val.trim().to_string();
            Ok(())
        })
        .map_err(|e| e.to_string()),
        _ => Err(format!("Unsupported config key `{key}`")),
    }
}
