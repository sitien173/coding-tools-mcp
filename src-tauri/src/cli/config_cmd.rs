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
                return Err("用法: coding-tools-mcp config set <KEY> <VALUE>".into());
            };
            apply_config_kv(key, val)?;
            let _ = try_send_daemon(&LocalDaemonRequest::Reload {
                tunnel_changed: false,
            })
            .await;
            println!("已更新配置 `{key}` = `{val}`");
            Ok(())
        }
        other => Err(format!("未知 `config` 子命令 `{other}`（支持: show, set）")),
    }
}

fn parse_bool_flag(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "on" | "yes" => Ok(true),
        "false" | "0" | "off" | "no" => Ok(false),
        _ => Err(format!("布尔参数 `{raw}` 无效，请使用 true 或 false")),
    }
}

fn apply_config_kv(key: &str, val: &str) -> Result<(), String> {
    match key {
        "port" => {
            let port: u16 = val.parse().map_err(|_| format!("无效端口号: {val}"))?;
            if port == 0 {
                return Err("端口号不能为 0".into());
            }
            DataStore::update_file(|d| {
                d.global_gateway.local_port = port;
                Ok(())
            })
            .map_err(|e| e.to_string())
        }
        "auth" => {
            if !matches!(val, "oauth" | "bearer" | "noauth") {
                return Err("`auth` 仅支持 oauth、bearer 或 noauth".into());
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
                return Err("`proxy-mode` 仅支持 none、system 或 manual".into());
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
        _ => Err(format!("不支持的配置键 `{key}`")),
    }
}
