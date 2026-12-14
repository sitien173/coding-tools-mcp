use axum::http::StatusCode;
use serde_json::{json, Value};

#[cfg(test)]
use crate::agent_context::render_skill_catalog;
use crate::mcp::gateway::{
    gateway_tool_definitions, is_gateway_tool, GatewayError, GatewayState, WorkspaceRegistry,
    WorkspaceRequestContext,
};
use crate::tools::{call_tool, list_tools_for_profile, wrap_mcp_tool_result, SharedToolContext};

pub type SharedState = SharedToolContext;

/// Map `review::find_review` error strings consistently to HTTP status codes across
/// both the local review HTTP routes and LAN peer review endpoints.
pub(crate) fn review_error_status(message: &str) -> StatusCode {
    match message {
        "invalid review token" => StatusCode::UNAUTHORIZED,
        "review expired" => StatusCode::GONE,
        _ => StatusCode::NOT_FOUND,
    }
}

/// Attach session context arguments expected by `history_manage` and `change_review`
/// without overriding explicit caller-provided keys.
pub(crate) fn inject_workspace_session_args(
    canonical_name: &str,
    args: &mut Value,
    logical_session_id: Option<&str>,
) {
    let Some(session_id) = logical_session_id else {
        return;
    };
    if canonical_name == "history_manage" && args.get("_host_session_key").is_none() {
        if !args.is_object() {
            *args = json!({});
        }
        args["_host_session_key"] = Value::String(session_id.to_string());
    }
    if canonical_name == "change_review"
        && args.get("scope").and_then(Value::as_str) == Some("session")
        && args.get("session_id").is_none()
    {
        if !args.is_object() {
            *args = json!({});
        }
        args["_review_session_id"] = Value::String(session_id.to_string());
    }
}

#[derive(Clone)]
pub struct GatewayResponse {
    pub body: Value,
    pub workspace: Option<WorkspaceRequestContext>,
    pub federated_workspace_id: Option<String>,
    pub execution_host: Option<String>,
}

mod dispatch;
mod scope;

pub use dispatch::handle_gateway_request;
pub use dispatch::handle_gateway_upstream_tool_call_async;
pub use scope::audit_workspace_hint;
use scope::*;

/// 中转层支持协商的 legacy-era MCP 协议版本，按版本升序排列。
///
/// 不要仅为了“跟版本”把 2026-07-28 加到这里：该版本进入 modern/stateless era，
/// 需要 server/discover、每请求 _meta、HTTP 版本/方法头校验以及无 initialize/session 的
/// 完整 transport 语义。只有这些行为一起实现并验证后才能对外宣称支持。
pub const SUPPORTED_PROTOCOL_VERSIONS: &[&str] =
    &["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"];
/// 客户端未声明协议版本时的兼容默认值，保持历史行为。
pub const DEFAULT_PROTOCOL_VERSION: &str = "2025-06-18";
/// 服务端支持的最新协议版本。
pub const LATEST_PROTOCOL_VERSION: &str = "2025-11-25";

/// 按 MCP 规则协商协议版本：支持集合内直接回显；未知版本回退到服务端最新版本，
/// 由客户端自行决定是否继续；缺省时沿用历史默认版本。
pub fn negotiate_protocol_version(requested: Option<&str>) -> &'static str {
    let requested = requested.map(str::trim).filter(|value| !value.is_empty());
    let Some(requested) = requested else {
        return DEFAULT_PROTOCOL_VERSION;
    };
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|version| *version == requested)
        .unwrap_or(LATEST_PROTOCOL_VERSION)
}

#[cfg(test)]
pub fn handle_request(state: &SharedState, body: &Value) -> Value {
    let method = body.get("method").and_then(Value::as_str).unwrap_or("");
    let id = body.get("id").cloned().unwrap_or(Value::Null);
    let params = body.get("params").cloned().unwrap_or(Value::Null);

    if id.is_null() && method.starts_with("notifications/") {
        return Value::Null;
    }

    let result = match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(Value::as_str);
            Ok(initialize_result(
                state,
                negotiate_protocol_version(requested),
            ))
        }
        "ping" => Ok(serde_json::json!({})),
        "tools/list" => {
            let tools = list_tools_for_profile(state.tool_profile.as_str());
            state.record_context_block("tool_definitions", &json!(tools));
            Ok(json!({ "tools": tools }))
        }
        "tools/call" => handle_tools_call(state, &params),
        _ => Err(serde_json::json!({
            "code": -32601,
            "message": format!("Method not found: {method}")
        })),
    };

    match result {
        Ok(result) => serde_json::json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => serde_json::json!({ "jsonrpc": "2.0", "id": id, "error": error }),
    }
}

#[cfg(test)]
fn initialize_result(state: &SharedState, protocol_version: &str) -> Value {
    let rules = crate::agent_context::bootstrap::workspace_rule_sections(state);
    let rule_body = |id: &str| {
        rules
            .iter()
            .find(|rule| rule.id == id)
            .map_or("", |rule| rule.body.as_str())
    };
    let base_instructions = if state.tool_profile.is_compact() {
        rule_body("compact_rules")
    } else {
        rule_body("base_rules")
    };
    let history_instructions = rule_body("history_rules");
    let review_instructions = rule_body("review_rules");
    let current_ai_instructions = state.current_ai_instructions();
    let configured = if current_ai_instructions.trim().is_empty() {
        String::new()
    } else {
        format!(
            "Configured agent instructions (global, workspace, repository sources):\n{}",
            current_ai_instructions.trim()
        )
    };
    let current_skills = state.current_skills();
    let skill_catalog = if state.tool_profile.is_compact() {
        String::new()
    } else {
        render_skill_catalog(&current_skills)
    };
    let history_context = crate::tools::history::context_snapshot(state)
        .ok()
        .flatten()
        .map(|value| {
            format!(
                "Selected workspace history context (revisioned snapshot; do not repeat in tool results):\n{}",
                serde_json::to_string(&value).unwrap_or_else(|_| "{}".into())
            )
        })
        .unwrap_or_default();
    state.record_context_block(
        "initialization_rules",
        &json!({
            "base": base_instructions,
            "history": history_instructions,
            "configured": configured,
            "skills": skill_catalog
        }),
    );
    if !history_context.is_empty() {
        state.record_context_block("history_snapshot", &Value::String(history_context.clone()));
    }
    let instructions = [
        base_instructions,
        history_instructions,
        review_instructions,
        configured.as_str(),
        skill_catalog.as_str(),
        history_context.as_str(),
    ]
    .into_iter()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    serde_json::json!({
        "protocolVersion": protocol_version,
        "capabilities": {
            "tools": { "listChanged": false },
            "logging": {}
        },
        "serverInfo": {
            "name": "coding-tools-mcp",
            "title": "Coding Tools MCP",
            "version": env!("CARGO_PKG_VERSION")
        },
        "instructions": instructions
    })
}

#[cfg(test)]
fn handle_tools_call(state: &SharedState, params: &Value) -> Result<Value, Value> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| serde_json::json!({ "code": -32602, "message": "Missing tool name" }))?;
    let args = tool_arguments(name, params);

    let canonical_name = crate::tools::registry::canonical_tool_name(name);
    let known = crate::tools::registry::exposed_tool_names(state.tool_profile.as_str());
    if !known.iter().any(|n| n == &canonical_name) {
        return Err(serde_json::json!({
            "code": -32602,
            "message": format!("Unknown tool: {name}"),
            "data": { "reason": "unknown_tool" }
        }));
    }

    let structured = call_tool(state.as_ref(), canonical_name, &args);
    let result = wrap_mcp_tool_result(canonical_name, &args, structured);
    state.record_context_block("tool_return", &result);
    Ok(result)
}

fn tool_arguments(name: &str, params: &Value) -> Value {
    let mut args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}));
    if name.starts_with("history_session_")
        || name == "history_manage"
        || name == "workspace_invoke"
    {
        if let Some(session_key) = params
            .get("_meta")
            .and_then(|meta| meta.get("openai/session"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            if !args.is_object() {
                args = serde_json::json!({});
            }
            args["_host_session_key"] = Value::String(session_key.to_string());
        }
    }
    args
}

#[cfg(test)]
mod tests;
