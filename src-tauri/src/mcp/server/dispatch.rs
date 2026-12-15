use super::*;
use crate::agent_context::bootstrap::{
    global_sections, global_skills, page_document, render_bootstrap_document, workspace_sections,
    BootstrapPageError, BootstrapSection,
};
use crate::settings::AppSettings;
use crate::tools::workspace::tool_ok;

const MAX_SELECT_INSTRUCTIONS_BYTES: usize = 16 * 1024;

// Both ordinary tool calls and workspace_invoke produce operation reviews.
// Keep the attachment behavior identical and bind it to the resolved workspace.
fn attach_review_session(
    request: &WorkspaceRequestContext,
    structured: &Value,
    session: Option<&str>,
) {
    if let (Some(session), Some(change)) =
        (session, structured.get("change_id").and_then(Value::as_str))
    {
        let _ = crate::review::attach_session(request.tools.workspace.root(), change, session);
    }
}

struct DispatchOutcome {
    result: Value,
    workspace: Option<WorkspaceRequestContext>,
    execution_host: Option<String>,
}

/// Handle one request for the 0.3 global MCP endpoint.
///
/// Workspace resolution happens before ordinary tool dispatch and returns an
/// immutable request-scoped ToolContext. A concurrent workspace_select call can therefore
/// only affect the *next* request from that MCP session.
pub fn handle_gateway_request(
    state: &GatewayState,
    session_id: Option<&str>,
    body: &Value,
) -> GatewayResponse {
    if let Some(session_id) = session_id {
        if !state.sessions.touch_existing(session_id) {
            return GatewayResponse {
                body: json!({
                    "jsonrpc": "2.0",
                    "id": body.get("id").cloned().unwrap_or(Value::Null),
                    "error": GatewayError::invalid(
                        "MCP_SESSION_INVALID",
                        "MCP session 不存在或已过期。请重新建立 MCP 连接并使用服务端返回的 session 标识。",
                    )
                    .to_rpc_error()
                }),
                workspace: None,
                execution_host: None,
            };
        }
    }
    let method = body.get("method").and_then(Value::as_str).unwrap_or("");
    let id = body.get("id").cloned().unwrap_or(Value::Null);
    let params = body.get("params").cloned().unwrap_or(Value::Null);

    if id.is_null() && method.starts_with("notifications/") {
        return GatewayResponse {
            body: Value::Null,
            workspace: None,
            execution_host: None,
        };
    }

    let mut workspace = None;
    let mut execution_host = None;
    let result = match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(Value::as_str);
            Ok(gateway_initialize_result(
                state,
                negotiate_protocol_version(requested),
            ))
        }
        "ping" => Ok(json!({})),
        "tools/list" => {
            let mut tools = gateway_scoped_tool_catalog();
            tools.extend(gateway_tool_definitions());
            let override_snap = state.settings_snapshot();
            tools.extend(
                state
                    .upstream
                    .exposed_tool_definitions(override_snap.as_ref()),
            );
            Ok(json!({ "tools": tools }))
        }
        "tools/call" => match handle_gateway_tools_call(state, session_id, &params) {
            Ok(outcome) => {
                workspace = outcome.workspace;
                execution_host = outcome.execution_host;
                Ok(outcome.result)
            }
            Err(error) => Err(error),
        },
        _ => Err(json!({
            "code": -32601,
            "message": format!("Method not found: {method}")
        })),
    };

    let body = match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => json!({ "jsonrpc": "2.0", "id": id, "error": error }),
    };
    GatewayResponse {
        body,
        workspace,
        execution_host,
    }
}

fn gateway_instructions(state: &GatewayState) -> String {
    let instructions = "Coding Tools MCP is a local-first coding runtime exposed through one Global MCP connection. The user-facing workflow is Workspace → Goal/Plan → Execution → History. Workspace data is isolated per workspace: call workspace_list when the target is unknown, then workspace_select for stateful clients that preserve the same MCP transport session. Do not infer a filesystem root or use the desktop UI selection as routing authority. If the client does not preserve MCP session state, or an ordinary tool reports WORKSPACE_NOT_SELECTED after selection, use workspace_invoke or pass explicit workspace_id for that operation instead of guessing or repeatedly selecting. Keep Planning as the durable source of intent and progress, Execution Ledger/checkpoints as the source of runtime progress and failures, Verification evidence as the completion gate, and History as the cross-session recovery record. When resuming existing work, continue the active Goal/Plan and its current execution checkpoint before creating duplicate work. workspace_invoke is one-off and never changes another request or Chat session. When a successful mutation returns review_url, surface that exact URL as the preferred inspection link; never reconstruct it or expose review_token separately. When the user asks for all current workspace changes, a PR-style overall diff, or all changes from the current chat/session, call change_review with scope=workspace or scope=session and surface the returned review_url. Before your first answer in each conversation, call agent_context_bootstrap and read every page until next_cursor is null.";
    let mut instructions = format!("{instructions} For a workspace where server_info reports history_recording=true, call history_manage with action=checkpoint at the end of every user-requested development task. Include the user's verbatim current request as raw_user_input, plus actual findings, changed files and tests. The first checkpoint can lazily create the history archive; bootstrap is optional. Do not claim a task was archived unless the tool confirms recorded=true. Never checkpoint when history recording is disabled; the server cannot recover text that was never sent to it.");
    let override_snap = state.settings_snapshot();
    if let Some(upstream_summary) = state
        .upstream
        .initialize_upstream_summary(override_snap.as_ref())
    {
        instructions.push_str(&upstream_summary);
    }
    instructions
}

fn gateway_initialize_result(state: &GatewayState, protocol_version: &str) -> Value {
    let registry_revision = state.registry.revision().unwrap_or_default();
    let configured_name = state
        .settings_snapshot()
        .unwrap_or_else(AppSettings::load_or_default)
        .global_mcp_server_name;
    let server_name = crate::settings::resolved_mcp_server_name(&configured_name);
    let server_title = crate::settings::resolved_mcp_server_title(&configured_name);
    let instructions = gateway_instructions(state);
    json!({
        "protocolVersion": protocol_version,
        "capabilities": {
            "tools": { "listChanged": true },
            "logging": {}
        },
        "serverInfo": {
            "name": server_name,
            "title": server_title,
            "version": env!("CARGO_PKG_VERSION")
        },
        "instructions": instructions,
        "_meta": {
            "workspaceRegistryRevision": registry_revision,
            "gatewayMode": "multi-workspace"
        }
    })
}

fn handle_gateway_tools_call(
    state: &GatewayState,
    session_id: Option<&str>,
    params: &Value,
) -> Result<DispatchOutcome, Value> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| json!({ "code": -32602, "message": "Missing tool name" }))?;
    let mut args = tool_arguments(name, params);

    if is_gateway_tool(name) {
        return handle_workspace_tool(state, session_id, name, &args);
    }

    let canonical_name = crate::tools::registry::canonical_tool_name(name);
    let request = match resolve_tool_workspace(state, session_id, &mut args) {
        Err(error)
            if canonical_name == "get_skill"
                && error["data"]["reason"] == "WORKSPACE_NOT_SELECTED" =>
        {
            return Ok(handle_global_get_skill(state, &args));
        }
        resolved => resolved?,
    };
    let logical_session_id = params
        .get("_meta")
        .and_then(|meta| meta.get("openai/session"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| session_id.map(str::to_string));

    run_local_tool(
        state,
        request,
        canonical_name,
        &mut args,
        logical_session_id.as_deref(),
        true,
    )
}

fn run_local_tool(
    state: &GatewayState,
    request: WorkspaceRequestContext,
    canonical_name: &str,
    args: &mut Value,
    logical_session_id: Option<&str>,
    attach_server_info: bool,
) -> Result<DispatchOutcome, Value> {
    ensure_gateway_tool_allowed(&request, canonical_name)?;
    inject_workspace_session_args(canonical_name, args, logical_session_id);
    let structured = call_tool(request.tools.as_ref(), canonical_name, args);
    attach_review_session(&request, &structured, logical_session_id);
    let mut result = wrap_mcp_tool_result(canonical_name, args, structured);
    if attach_server_info && canonical_name == "server_info" {
        attach_gateway_server_info(&mut result, state, &request);
    }
    if !attach_server_info {
        if let Some(object) = result
            .get_mut("structuredContent")
            .and_then(Value::as_object_mut)
        {
            object.insert(
                "gateway_workspace".into(),
                json!({
                    "id": request.profile.id,
                    "name": request.profile.name,
                    "active_workspace_changed": false
                }),
            );
        }
    }
    request.tools.record_context_block("tool_return", &result);
    Ok(DispatchOutcome {
        result,
        workspace: Some(request),
        execution_host: Some("local".into()),
    })
}

fn handle_workspace_tool(
    state: &GatewayState,
    session_id: Option<&str>,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    match name {
        "workspace_list" => handle_workspace_list(state, name, args),
        "workspace_current" => handle_workspace_current(state, session_id, name, args),
        "workspace_select" => handle_workspace_select(state, session_id, name, args),
        "workspace_invoke" => handle_workspace_invoke(state, session_id, args),
        "agent_context_bootstrap" => handle_agent_context_bootstrap(state, session_id, args),
        _ => Err(GatewayError::invalid(
            "UNKNOWN_GATEWAY_TOOL",
            format!("Unknown gateway tool: {name}"),
        )
        .to_rpc_error()),
    }
}
fn workspace_list_data(state: &GatewayState) -> Result<Value, Value> {
    let workspaces = state.registry.descriptors().map_err(|message| {
        GatewayError::internal("WORKSPACE_REGISTRY_UNAVAILABLE", message).to_rpc_error()
    })?;
    let revision = WorkspaceRegistry::revision_for(&workspaces);
    Ok(tool_ok(json!({
        "workspaces": workspaces,
        "count": workspaces.len(),
        "registry_revision": revision
    })))
}
fn handle_workspace_list(
    state: &GatewayState,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let structured = workspace_list_data(state)?;
    Ok(DispatchOutcome {
        result: wrap_mcp_tool_result(name, args, structured),
        workspace: None,
        execution_host: Some("local".into()),
    })
}
fn handle_workspace_current(
    state: &GatewayState,
    session_id: Option<&str>,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let session_id = require_gateway_session(session_id)?;
    let scope = state.sessions.current(session_id);
    let workspace = scope
        .active_workspace_id
        .and_then(|id| match state.registry.resolve(&id) {
            Ok(profile) => Some(crate::mcp::gateway::WorkspaceDescriptor::from(&profile)),
            Err(_) => {
                state.sessions.clear_selection(session_id);
                None
            }
        });
    let structured = tool_ok(json!({
        "session_id": session_id,
        "workspace": workspace,
        "selected": workspace.is_some()
    }));
    Ok(DispatchOutcome {
        result: wrap_mcp_tool_result(name, args, structured),
        workspace: None,
        execution_host: Some("local".into()),
    })
}
fn handle_workspace_select(
    state: &GatewayState,
    session_id: Option<&str>,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let session_id = require_gateway_session(session_id)?;
    let raw_workspace_id = required_string(args, "workspace_id")?;
    let request = state
        .select_workspace(session_id, raw_workspace_id.trim())
        .map_err(|error| error.to_rpc_error())?;
    let instructions = crate::util::text::truncate_utf8_with_ellipsis(
        &request.tools.current_ai_instructions(),
        MAX_SELECT_INSTRUCTIONS_BYTES,
    );
    let skills = request
        .tools
        .current_skills()
        .into_iter()
        .take(50)
        .map(|entry| entry.descriptor)
        .collect::<Vec<_>>();
    let structured = tool_ok(json!({
        "session_id": session_id,
        "workspace": crate::mcp::gateway::WorkspaceDescriptor::from(&request.profile),
        "tool_profile": request.tools.tool_profile.as_str(),
        "permission_mode": request.tools.policy.permission_mode.as_str(),
        "history_recording": request.tools.history_recording,
        "agent_instructions": instructions,
        "skills": skills,
        "message": "Workspace 已绑定到当前 MCP session；后续普通工具调用将使用该 Workspace。"
    }));
    Ok(DispatchOutcome {
        result: wrap_mcp_tool_result(name, args, structured),
        workspace: Some(request),
        execution_host: Some("local".into()),
    })
}

fn tool_summaries() -> Vec<Value> {
    let mut tools = gateway_scoped_tool_catalog();
    tools.extend(gateway_tool_definitions());
    tools
        .iter()
        .filter_map(|tool| {
            let name = tool.get("name").and_then(Value::as_str)?;
            let text = |key: &str| tool.get(key).and_then(Value::as_str).unwrap_or(name);
            Some(json!({
                "name": name,
                "title": text("title"),
                "description": text("description"),
            }))
        })
        .collect()
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tools_section_body() -> String {
    tool_summaries()
        .iter()
        .map(|tool| {
            let field = |key: &str| tool[key].as_str().unwrap_or_default();
            format!(
                "- {}: {}: {}",
                field("name"),
                field("title"),
                one_line(field("description"))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn bootstrap_section(id: &str, title: &str, body: String) -> BootstrapSection {
    BootstrapSection {
        id: id.into(),
        title: title.into(),
        body,
    }
}

fn take_section(sections: &mut Vec<BootstrapSection>, id: &str) -> Result<BootstrapSection, Value> {
    let index = sections
        .iter()
        .position(|section| section.id == id)
        .ok_or_else(|| {
            GatewayError::internal(
                "BOOTSTRAP_SECTION_MISSING",
                format!("workspace context is missing the {id} section"),
            )
            .to_rpc_error()
        })?;
    Ok(sections.remove(index))
}

fn workspace_info_body(
    descriptor: &crate::mcp::gateway::WorkspaceDescriptor,
    tool_profile: &str,
    permission_mode: &str,
    history_recording: bool,
) -> String {
    format!(
        "- id: {}\n- name: {}\n- root: {}\n- tool_profile: {tool_profile}\n- permission_mode: {permission_mode}\n- history_recording: {history_recording}",
        descriptor.id, descriptor.name, descriptor.path
    )
}
fn skills_for_structured(skills: Vec<crate::agent_context::SkillDescriptor>) -> Value {
    json!(skills
        .into_iter()
        .map(|d| json!({ "id": d.id, "name": d.name, "description": one_line(&d.description) }))
        .collect::<Vec<_>>())
}

const BOOTSTRAP_SKILL_LIMIT: usize = 50;

/// Read-only bootstrap document. Resolves the workspace from the `workspace_id`
/// argument, then the session selection, else none. Never changes the session
/// selection: it uses `workspace_by_id` only.
fn handle_agent_context_bootstrap(
    state: &GatewayState,
    session_id: Option<&str>,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let cursor = match args.get("cursor") {
        None | Some(Value::Null) => 0,
        Some(value) => value.as_u64().map(|v| v as usize).ok_or_else(|| {
            GatewayError::invalid("INVALID_CURSOR", "cursor must be an integer >= 0").to_rpc_error()
        })?,
    };
    let max_bytes = match args.get("max_bytes") {
        None | Some(Value::Null) => None,
        Some(value) => Some(value.as_u64().map(|v| v as usize).ok_or_else(|| {
            GatewayError::invalid("INVALID_ARGUMENT", "max_bytes must be an integer >= 1")
                .to_rpc_error()
        })?),
    };
    let expected_hash = args
        .get("expected_hash")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let explicit = args
        .get("workspace_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let scope_id = explicit.clone().or_else(|| {
        session_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .and_then(|session| state.sessions.current(session).active_workspace_id)
    });
    let probe_session = session_id.unwrap_or("request-scoped");

    let mut sections = vec![bootstrap_section(
        "system_prompt",
        "System Prompt",
        gateway_instructions(state),
    )];
    let mut workspace = Value::Null;
    let mut first_page_skills = json!([]);

    let resolved_local = match scope_id.as_deref() {
        Some(local_id) => match state.workspace_by_id(probe_session, local_id) {
            Ok(request) => Some(request),
            Err(error) if explicit.is_some() => return Err(error.to_rpc_error()),
            Err(_) => None,
        },
        None => None,
    };

    if let Some(request) = resolved_local {
        let ctx = &request.tools;
        let descriptor = crate::mcp::gateway::WorkspaceDescriptor::from(&request.profile);
        let mut ws = workspace_sections(ctx);
        let rules = take_section(&mut ws, "workspace_rules")?;
        sections[0].body = format!("{}\n\n{}", sections[0].body, rules.body);
        sections.push(bootstrap_section(
            "workspace_info",
            "Workspace",
            workspace_info_body(
                &descriptor,
                ctx.tool_profile.as_str(),
                ctx.policy.permission_mode.as_str(),
                ctx.history_recording,
            ),
        ));
        sections.push(take_section(&mut ws, "instructions")?);
        sections.push(take_section(&mut ws, "skills")?);
        sections.push(bootstrap_section("tools", "Tools", tools_section_body()));
        sections.extend(ws);
        first_page_skills = skills_for_structured(
            ctx.current_skills()
                .into_iter()
                .take(BOOTSTRAP_SKILL_LIMIT)
                .map(|entry| entry.descriptor)
                .collect(),
        );
        workspace = json!(descriptor);
    } else {
        let global = state.effective_settings();
        let (global_context, global_skills) = global_sections(
            &global.global_ai_instructions,
            &global_agent_context_config(&global),
        );
        sections.extend(global_context);
        first_page_skills = skills_for_structured(
            global_skills
                .into_iter()
                .take(BOOTSTRAP_SKILL_LIMIT)
                .collect(),
        );
        sections.push(bootstrap_section("tools", "Tools", tools_section_body()));
        let listing = workspace_list_data(state)?;
        let lines = listing["workspaces"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        format!(
                            "- {}: {}",
                            item["id"].as_str().unwrap_or_default(),
                            item["name"].as_str().unwrap_or_default()
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        sections.push(bootstrap_section("workspaces", "Workspaces", lines));
    }

    let document = render_bootstrap_document(&sections);
    let page =
        page_document(&document, cursor, max_bytes, expected_hash).map_err(
            |error| match error {
                BootstrapPageError::InvalidCursor => GatewayError::invalid(
                    "INVALID_CURSOR",
                    "cursor is not a valid page offset for this document",
                )
                .to_rpc_error(),
                BootstrapPageError::ContextChanged { content_hash } => {
                    let mut rpc = GatewayError::invalid(
                    "CONTEXT_CHANGED",
                    "The context changed since expected_hash was issued. Restart from cursor 0.",
                )
                .to_rpc_error();
                    rpc["data"]["content_hash"] = Value::String(content_hash);
                    rpc
                }
            },
        )?;

    let next_cursor = page.next_cursor.map_or(Value::Null, |next| json!(next));
    let footer = format!(
        "next_cursor: {} content_hash: {}",
        page.next_cursor
            .map_or_else(|| "null".to_string(), |next| next.to_string()),
        page.content_hash
    );
    let mut structured = json!({
        "cursor": page.cursor,
        "next_cursor": next_cursor,
        "total_bytes": page.total_bytes,
        "content_hash": page.content_hash,
        "workspace": workspace,
        "sections": sections.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        "degraded": false,
    });
    if page.cursor == 0 {
        structured["skills"] = first_page_skills;
    }
    Ok(DispatchOutcome {
        result: json!({
            "content": [{ "type": "text", "text": format!("{}\n{footer}", page.text) }],
            "structuredContent": tool_ok(structured),
            "isError": false
        }),
        workspace: None,
        execution_host: Some("local".into()),
    })
}

fn global_agent_context_config(
    global: &AppSettings,
) -> crate::agent_context::AgentContextRuntimeConfig {
    crate::agent_context::AgentContextRuntimeConfig {
        instruction_sources: global.global_instruction_sources.clone(),
        skill_sources: global.global_skill_sources.clone(),
        custom_instruction_paths: global.global_custom_instruction_paths.clone(),
        custom_skill_paths: global.global_custom_skill_paths.clone(),
        disabled_instruction_ids: global.global_disabled_instruction_ids.clone(),
        disabled_skill_ids: global.global_disabled_skill_ids.clone(),
    }
}

/// `get_skill` without a workspace loads a global skill from the home directory.
fn handle_global_get_skill(state: &GatewayState, args: &Value) -> DispatchOutcome {
    let skills = global_skills(&global_agent_context_config(&state.effective_settings()));
    let structured = match crate::tools::skill::select_skill(&skills, |skill| skill, args) {
        Ok(skill) => match crate::agent_context::read_skill_body(&skill.path) {
            Some(body) => tool_ok(json!({ "skill": skill, "content": body })),
            None => crate::tools::workspace::tool_err(
                crate::tools::workspace::WorkspaceError::not_found(
                    "Global skill file is not readable",
                ),
            ),
        },
        Err(error) => crate::tools::workspace::tool_err(error),
    };
    DispatchOutcome {
        result: wrap_mcp_tool_result("get_skill", args, structured),
        workspace: None,
        execution_host: Some("local".into()),
    }
}

fn handle_workspace_invoke(
    state: &GatewayState,
    session_id: Option<&str>,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let session_id = require_gateway_session(session_id)?;
    let raw_workspace_id = required_string(args, "workspace_id")?;
    let nested_name = required_string(args, "tool")?;
    if is_gateway_tool(nested_name) {
        return Err(GatewayError::invalid(
            "NESTED_GATEWAY_TOOL_NOT_ALLOWED",
            "workspace_invoke 只能调用普通 Workspace 工具，不能递归调用 workspace_* 工具。",
        )
        .to_rpc_error());
    }
    let canonical_name = crate::tools::registry::canonical_tool_name(nested_name);
    let mut nested_args = args
        .get("arguments")
        .cloned()
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    // The outer workspace_id is the authoritative scope for workspace_invoke.
    // Ignore a nested scope field so it can never redirect the request.
    remove_workspace_scope(&mut nested_args)?;
    let logical_session_id = args
        .get("_host_session_key")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(session_id);

    let request = state
        .workspace_by_id(session_id, raw_workspace_id.trim())
        .map_err(|error| error.to_rpc_error())?;
    if canonical_name == "history_manage" {
        nested_args["_host_session_key"] = Value::String(logical_session_id.to_string());
    }
    run_local_tool(
        state,
        request,
        canonical_name,
        &mut nested_args,
        Some(logical_session_id),
        false,
    )
}

/// Pure-async dispatch path for aggregated upstream MCP `tools/call` requests,
/// avoiding holding a `spawn_blocking` worker thread while awaiting external I/O.
pub async fn handle_gateway_upstream_tool_call_async(
    state: &GatewayState,
    session_id: Option<&str>,
    body: &Value,
) -> GatewayResponse {
    if let Some(session_id) = session_id {
        if !state.sessions.touch_existing(session_id) {
            return GatewayResponse {
                body: json!({
                    "jsonrpc": "2.0",
                    "id": body.get("id").cloned().unwrap_or(Value::Null),
                    "error": GatewayError::invalid(
                        "MCP_SESSION_INVALID",
                        "MCP session 不存在或已过期。请重新建立 MCP 连接并使用服务端返回的 session 标识。",
                    )
                    .to_rpc_error()
                }),
                workspace: None,
                execution_host: None,
            };
        }
    }
    let id = body.get("id").cloned().unwrap_or(Value::Null);
    let params = body.get("params").cloned().unwrap_or(Value::Null);
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return GatewayResponse {
            body: json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32602, "message": "Missing tool name" }
            }),
            workspace: None,
            execution_host: None,
        };
    };
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let override_snap = state.settings_snapshot();
    match state
        .upstream
        .handle_tool_call(name, &args, override_snap.as_ref())
        .await
    {
        Ok(outcome) => GatewayResponse {
            body: json!({ "jsonrpc": "2.0", "id": id, "result": outcome.result }),
            workspace: None,
            execution_host: Some(outcome.execution_host),
        },
        Err(error) => GatewayResponse {
            body: json!({ "jsonrpc": "2.0", "id": id, "error": error }),
            workspace: None,
            execution_host: None,
        },
    }
}

fn ensure_gateway_tool_allowed(request: &WorkspaceRequestContext, name: &str) -> Result<(), Value> {
    let gateway_surface = crate::tools::registry::exposed_tool_names("compact");
    let workspace_surface =
        crate::tools::registry::exposed_tool_names(request.tools.tool_profile.as_str());
    if gateway_surface.contains(&name) && workspace_surface.contains(&name) {
        return Ok(());
    }
    Err(GatewayError::invalid(
        "TOOL_NOT_AVAILABLE_IN_WORKSPACE",
        format!(
            "工具 {name} 不在当前 Workspace 的可用工具档位 {} 中。",
            request.tools.tool_profile.as_str()
        ),
    )
    .to_rpc_error())
}

fn require_gateway_session(session_id: Option<&str>) -> Result<&str, Value> {
    session_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            GatewayError::invalid(
                "MCP_SESSION_REQUIRED",
                "当前请求缺少 MCP session 标识，无法安全维护 Workspace 选择。请刷新 MCP 连接后重试。",
            )
            .to_rpc_error()
        })
}

fn required_string<'a>(args: &'a Value, key: &str) -> Result<&'a str, Value> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            GatewayError::invalid(
                "INVALID_ARGUMENT",
                format!("Missing or empty argument: {key}"),
            )
            .to_rpc_error()
        })
}
