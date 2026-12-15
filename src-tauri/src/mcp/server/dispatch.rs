use super::*;
use crate::agent_context::bootstrap::{
    global_sections, global_skills, page_document, render_bootstrap_document, workspace_sections,
    BootstrapPageError, BootstrapSection,
};
use crate::lan_peer::client::{forward_workspace_context, ContextProbeError};
use crate::lan_peer::{
    federated_device_list, federated_workspace_descriptors, format_remote_workspace_scope,
    forward_computer_tool, forward_workspace_select, forward_workspace_tool,
    identity_from_settings, lookup_remote_workspace_descriptor, parse_workspace_scope,
    PeerDeviceMetaDto, WorkspaceTarget,
};
use crate::settings::{AppSettings, LanFederationConfig};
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
    federated_workspace_id: Option<String>,
    execution_host: Option<String>,
}

/// Handle one request for the 0.3 global MCP endpoint.
///
/// Workspace resolution happens before ordinary tool dispatch and returns an
/// immutable request-scoped ToolContext (or routes across a single authenticated
/// LAN hop to a paired peer). A concurrent workspace_select call can therefore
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
                federated_workspace_id: None,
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
            federated_workspace_id: None,
            execution_host: None,
        };
    }

    let mut workspace = None;
    let mut federated_workspace_id = None;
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
            tools.extend(crate::computer::tool_definitions());
            let override_snap = state.settings_snapshot();
            tools.extend(
                state
                    .upstream
                    .exposed_tool_definitions(override_snap.as_ref()),
            );
            Ok(json!({ "tools": tools }))
        }
        "tools/call" => match handle_gateway_tools_call(state, session_id, &id, &params) {
            Ok(outcome) => {
                workspace = outcome.workspace;
                federated_workspace_id = outcome.federated_workspace_id;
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
        federated_workspace_id,
        execution_host,
    }
}

fn gateway_instructions(state: &GatewayState) -> String {
    let instructions = "Coding Tools MCP is a local-first coding runtime exposed through one Global MCP connection with optional LAN peer federation across multiple computers (macOS / Windows / Linux). The user-facing workflow is Device/Workspace → Goal/Plan → Execution → History. Workspace data is isolated per device and per workspace: call workspace_list (and device_list when checking connected computers) when the target is unknown, then workspace_select for stateful clients that preserve the same MCP transport session. Remote paired workspaces use composite IDs of the form {device_id}:{workspace_id}; always verify the device metadata before mutating when multiple computers share identical project names. Do not infer a filesystem root or use the desktop UI selection as routing authority. If the client does not preserve MCP session state, or an ordinary tool reports WORKSPACE_NOT_SELECTED after selection, use workspace_invoke or pass explicit workspace_id for that operation instead of guessing or repeatedly selecting. For Computer Use tools (computer_session, computer_observe, computer_action) in a multi-device LAN setup, pass device_id from device_list to target a specific computer's screen. Keep Planning as the durable source of intent and progress, Execution Ledger/checkpoints as the source of runtime progress and failures, Verification evidence as the completion gate, and History as the cross-session recovery record. When resuming existing work, continue the active Goal/Plan and its current execution checkpoint before creating duplicate work. workspace_invoke is one-off and never changes another request or Chat session. When a successful mutation returns review_url, surface that exact URL as the preferred inspection link; never reconstruct it or expose review_token separately. When the user asks for all current workspace changes, a PR-style overall diff, or all changes from the current chat/session, call change_review with scope=workspace or scope=session and surface the returned review_url. Before your first answer in each conversation, call agent_context_bootstrap and read every page until next_cursor is null.";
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
            "gatewayMode": "multi-workspace-lan-federated"
        }
    })
}

fn handle_gateway_tools_call(
    state: &GatewayState,
    session_id: Option<&str>,
    request_id: &Value,
    params: &Value,
) -> Result<DispatchOutcome, Value> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| json!({ "code": -32602, "message": "Missing tool name" }))?;
    let mut args = tool_arguments(name, params);

    if matches!(
        name,
        "computer_session" | "computer_observe" | "computer_action"
    ) {
        return handle_computer_tool(state, session_id, request_id, name, &mut args);
    }

    if is_gateway_tool(name) {
        return handle_workspace_tool(state, session_id, request_id, name, &args);
    }

    let canonical_name = crate::tools::registry::canonical_tool_name(name);
    let resolved = match resolve_tool_workspace(state, session_id, &mut args) {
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

    match resolved {
        ResolvedToolWorkspace::Local(request) => run_local_tool(
            state,
            *request,
            canonical_name,
            &mut args,
            logical_session_id.as_deref(),
            true,
        ),
        ResolvedToolWorkspace::Remote {
            session_id: fallback_session,
            device_id,
            workspace_id,
            qualified_id,
        } => {
            let override_snap = state.settings_snapshot();
            let effective_session = logical_session_id
                .as_deref()
                .unwrap_or(fallback_session.as_str());
            run_remote_tool(RemoteToolCall {
                settings_override: override_snap.as_ref(),
                device_id: &device_id,
                workspace_id: &workspace_id,
                qualified_id,
                canonical_name,
                args: &args,
                logical_session_id: effective_session,
                request_id,
                tag_one_off_workspace: false,
            })
        }
    }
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
        federated_workspace_id: None,
        execution_host: Some("local".into()),
    })
}

struct RemoteToolCall<'a> {
    settings_override: Option<&'a AppSettings>,
    device_id: &'a str,
    workspace_id: &'a str,
    qualified_id: String,
    canonical_name: &'a str,
    args: &'a Value,
    logical_session_id: &'a str,
    request_id: &'a Value,
    tag_one_off_workspace: bool,
}

fn run_remote_tool(call: RemoteToolCall<'_>) -> Result<DispatchOutcome, Value> {
    let RemoteToolCall {
        settings_override,
        device_id,
        workspace_id,
        qualified_id,
        canonical_name,
        args,
        logical_session_id,
        request_id,
        tag_one_off_workspace,
    } = call;
    let gateway_surface = crate::tools::registry::exposed_tool_names("compact");
    if !gateway_surface.contains(&canonical_name) {
        return Err(GatewayError::invalid(
            "TOOL_NOT_AVAILABLE_IN_WORKSPACE",
            format!("工具 {canonical_name} 不在 Global MCP 可用工具列表中。"),
        )
        .to_rpc_error());
    }
    let (peer, mut result) = forward_workspace_tool(
        settings_override,
        device_id,
        workspace_id,
        canonical_name,
        args,
        Some(logical_session_id),
        request_id,
    )?;
    if tag_one_off_workspace {
        if let Some(object) = result
            .get_mut("structuredContent")
            .and_then(Value::as_object_mut)
        {
            object.insert(
                "gateway_workspace".into(),
                json!({
                    "id": qualified_id,
                    "deviceId": peer.device_id,
                    "deviceName": peer.device_name,
                    "active_workspace_changed": false
                }),
            );
        }
    }
    Ok(DispatchOutcome {
        result,
        workspace: None,
        federated_workspace_id: Some(qualified_id),
        execution_host: Some(format!("peer:{} ({})", peer.device_id, peer.device_name)),
    })
}

fn handle_computer_tool(
    state: &GatewayState,
    session_id: Option<&str>,
    request_id: &Value,
    name: &str,
    args: &mut Value,
) -> Result<DispatchOutcome, Value> {
    let Some(session) = session_id.filter(|id| state.sessions.is_server_issued(id)) else {
        return Ok(DispatchOutcome {
            result: json!({
                "isError": true,
                "content": [{ "type": "text", "text": "COMPUTER_SESSION_REQUIRED: Computer Use 仅接受服务器签发的 MCP 会话。请重新 initialize 并保留 mcp-session-id 请求头。" }],
                "structuredContent": { "ok": false, "error": "COMPUTER_SESSION_REQUIRED" }
            }),
            workspace: None,
            federated_workspace_id: None,
            execution_host: None,
        });
    };
    let explicit_device = if let Some(object) = args.as_object_mut() {
        object.remove("session_token");
        object
            .remove("device_id")
            .and_then(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
    } else {
        None
    };

    let override_snap = state.settings_snapshot();
    let (lan, _) = identity_from_settings(override_snap.as_ref());

    if let Some(target_dev) = explicit_device {
        if target_dev != "local" && target_dev != "self" && target_dev != lan.device_id {
            let (peer, result) = forward_computer_tool(
                override_snap.as_ref(),
                &target_dev,
                name,
                args,
                session,
                request_id,
            )?;
            return Ok(DispatchOutcome {
                result,
                workspace: None,
                federated_workspace_id: None,
                execution_host: Some(format!("peer:{} ({})", peer.device_id, peer.device_name)),
            });
        }
    } else if lan.enabled && lan.paired_peers.iter().any(|p| p.enabled) {
        let local_ws_count = state.registry.list().map(|v| v.len()).unwrap_or_default();
        let devices = federated_device_list(local_ws_count, override_snap.as_ref());
        let remote_cu: Vec<_> = devices
            .iter()
            .filter(|d| !d.is_local && d.online && d.computer_use_enabled)
            .collect();
        let local_cu = cfg!(target_os = "macos") && crate::computer::local_policy_present();
        if !remote_cu.is_empty() && (local_cu || !cfg!(target_os = "macos")) {
            let mut candidates = Vec::new();
            if cfg!(target_os = "macos") {
                candidates.push(format!("local ({})", lan.device_name));
            }
            for peer in remote_cu {
                candidates.push(format!("{} ({})", peer.device_id, peer.device_name));
            }
            let message = format!(
                "COMPUTER_DEVICE_AMBIGUOUS: 检测到局域网存在可用的远端屏幕控制设备，请在调用 {name} 时显式传入 device_id（可选设备: {}；也可先调用 device_list 查看）。",
                candidates.join(", ")
            );
            return Ok(DispatchOutcome {
                result: json!({
                    "isError": true,
                    "content": [{ "type": "text", "text": message }],
                    "structuredContent": {
                        "ok": false,
                        "error": "COMPUTER_DEVICE_AMBIGUOUS",
                        "candidates": candidates,
                    }
                }),
                workspace: None,
                federated_workspace_id: None,
                execution_host: None,
            });
        }
    }

    Ok(DispatchOutcome {
        result: crate::computer::call_tool(name, Some(session), args),
        workspace: None,
        federated_workspace_id: None,
        execution_host: Some("local".into()),
    })
}

fn handle_workspace_tool(
    state: &GatewayState,
    session_id: Option<&str>,
    request_id: &Value,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let override_snap = state.settings_snapshot();
    let (lan, _) = identity_from_settings(override_snap.as_ref());

    match name {
        "device_list" => handle_device_list(state, &lan, override_snap.as_ref(), name, args),
        "workspace_list" => handle_workspace_list(state, &lan, override_snap.as_ref(), name, args),
        "workspace_current" => {
            handle_workspace_current(state, &lan, override_snap.as_ref(), session_id, name, args)
        }
        "workspace_select" => {
            handle_workspace_select(state, &lan, override_snap.as_ref(), session_id, name, args)
        }
        "workspace_invoke" => handle_workspace_invoke(
            state,
            &lan,
            override_snap.as_ref(),
            session_id,
            request_id,
            args,
        ),
        "agent_context_bootstrap" => {
            handle_agent_context_bootstrap(state, &lan, override_snap.as_ref(), session_id, args)
        }
        _ => Err(GatewayError::invalid(
            "UNKNOWN_GATEWAY_TOOL",
            format!("Unknown gateway tool: {name}"),
        )
        .to_rpc_error()),
    }
}

fn handle_device_list(
    state: &GatewayState,
    lan: &LanFederationConfig,
    override_snap: Option<&AppSettings>,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let local_count = state
        .registry
        .descriptors()
        .map(|v| v.len())
        .unwrap_or_default();
    let devices = federated_device_list(local_count, override_snap);
    let structured = tool_ok(json!({
        "local_device_id": lan.device_id,
        "count": devices.len(),
        "devices": devices,
    }));
    Ok(DispatchOutcome {
        result: wrap_mcp_tool_result(name, args, structured),
        workspace: None,
        federated_workspace_id: None,
        execution_host: Some("local".into()),
    })
}

fn workspace_list_data(
    state: &GatewayState,
    lan: &LanFederationConfig,
    override_snap: Option<&AppSettings>,
) -> Result<Value, Value> {
    let local_workspaces = state.registry.descriptors().map_err(|message| {
        GatewayError::internal("WORKSPACE_REGISTRY_UNAVAILABLE", message).to_rpc_error()
    })?;
    let revision = WorkspaceRegistry::revision_for(&local_workspaces);
    let has_enabled_peers = lan.enabled && lan.paired_peers.iter().any(|p| p.enabled);
    Ok(if has_enabled_peers {
        let (workspaces, devices) =
            federated_workspace_descriptors(local_workspaces, override_snap);
        tool_ok(json!({
            "workspaces": workspaces,
            "count": workspaces.len(),
            "registry_revision": revision,
            "devices": devices,
        }))
    } else {
        tool_ok(json!({
            "workspaces": local_workspaces,
            "count": local_workspaces.len(),
            "registry_revision": revision
        }))
    })
}

fn handle_workspace_list(
    state: &GatewayState,
    lan: &LanFederationConfig,
    override_snap: Option<&AppSettings>,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let structured = workspace_list_data(state, lan, override_snap)?;
    Ok(DispatchOutcome {
        result: wrap_mcp_tool_result(name, args, structured),
        workspace: None,
        federated_workspace_id: None,
        execution_host: Some("local".into()),
    })
}

fn handle_workspace_current(
    state: &GatewayState,
    lan: &LanFederationConfig,
    override_snap: Option<&AppSettings>,
    session_id: Option<&str>,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let session_id = require_gateway_session(session_id)?;
    let scope = state.sessions.current(session_id);
    let workspace = match scope.active_workspace_id {
        Some(id) => match parse_workspace_scope(&id, &lan.device_id) {
            Ok(WorkspaceTarget::Local(local_id)) => match state.registry.resolve(&local_id) {
                Ok(profile) => Some(crate::mcp::gateway::WorkspaceDescriptor::from(&profile)),
                Err(_) => {
                    state.sessions.clear_selection(session_id);
                    None
                }
            },
            Ok(WorkspaceTarget::Remote {
                device_id,
                workspace_id,
            }) => match lan
                .paired_peers
                .iter()
                .find(|p| p.device_id == device_id && p.enabled)
            {
                Some(peer) => {
                    let qualified = format_remote_workspace_scope(&device_id, &workspace_id);
                    Some(
                        lookup_remote_workspace_descriptor(
                            override_snap,
                            &device_id,
                            &workspace_id,
                        )
                        .unwrap_or_else(|| {
                            crate::mcp::gateway::WorkspaceDescriptor {
                                id: qualified,
                                name: workspace_id.clone(),
                                path: String::new(),
                                qualified_name: Some(format!(
                                    "[远端 · {}] {workspace_id}",
                                    peer.device_name
                                )),
                                device: Some(PeerDeviceMetaDto {
                                    device_id: peer.device_id.clone(),
                                    device_name: peer.device_name.clone(),
                                    is_local: false,
                                    os: peer.os.clone(),
                                    arch: peer.arch.clone(),
                                    online: false,
                                    access_mode: "full".into(),
                                }),
                            }
                        }),
                    )
                }
                None => {
                    state.sessions.clear_selection(session_id);
                    None
                }
            },
            Err(_) => {
                state.sessions.clear_selection(session_id);
                None
            }
        },
        None => None,
    };
    let structured = tool_ok(json!({
        "session_id": session_id,
        "workspace": workspace,
        "selected": workspace.is_some()
    }));
    Ok(DispatchOutcome {
        result: wrap_mcp_tool_result(name, args, structured),
        workspace: None,
        federated_workspace_id: None,
        execution_host: Some("local".into()),
    })
}

fn handle_workspace_select(
    state: &GatewayState,
    lan: &LanFederationConfig,
    override_snap: Option<&AppSettings>,
    session_id: Option<&str>,
    name: &str,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let session_id = require_gateway_session(session_id)?;
    let raw_workspace_id = required_string(args, "workspace_id")?;
    let target =
        parse_workspace_scope(raw_workspace_id, &lan.device_id).map_err(|e| e.to_rpc_error())?;

    match target {
        WorkspaceTarget::Local(local_id) => {
            let request = state
                .select_workspace(session_id, &local_id)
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
                federated_workspace_id: None,
                execution_host: Some("local".into()),
            })
        }
        WorkspaceTarget::Remote {
            device_id,
            workspace_id,
        } => {
            if !state.sessions.contains(session_id) {
                return Err(GatewayError::invalid(
                    "MCP_SESSION_INVALID",
                    "MCP session 不存在或已过期。请重新建立 MCP 连接并使用服务端返回的 session 标识。",
                )
                .to_rpc_error());
            }
            let (descriptor, probe) =
                forward_workspace_select(override_snap, session_id, &device_id, &workspace_id)?;
            let qualified_id = descriptor.id.clone();
            if !state.sessions.select(session_id, qualified_id.clone()) {
                return Err(GatewayError::invalid(
                    "MCP_SESSION_INVALID",
                    "MCP session 不存在或已过期。请重新建立 MCP 连接并使用服务端返回的 session 标识。",
                )
                .to_rpc_error());
            }
            let peer_name = descriptor
                .device
                .as_ref()
                .map(|d| d.device_name.clone())
                .unwrap_or_else(|| device_id.clone());
            let structured = tool_ok(json!({
                "session_id": session_id,
                "workspace": descriptor,
                "tool_profile": probe["tool_profile"].as_str().unwrap_or("compact"),
                "permission_mode": probe["permission_mode"].as_str().unwrap_or("trusted"),
                "history_recording": probe["history_recording"].as_bool().unwrap_or(false),
                "agent_instructions": probe["agent_instructions"].as_str().unwrap_or(""),
                "skills": probe.get("skills").cloned().unwrap_or_else(|| json!([])),
                "message": format!("远端配对设备 {peer_name} 的 Workspace 已绑定到当前 MCP session；后续普通工具调用将自动单跳路由至该设备。")
            }));
            Ok(DispatchOutcome {
                result: wrap_mcp_tool_result(name, args, structured),
                workspace: None,
                federated_workspace_id: Some(qualified_id),
                execution_host: Some(format!("peer:{device_id} ({peer_name})")),
            })
        }
    }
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
    device: &str,
) -> String {
    format!(
        "- id: {}\n- name: {}\n- root: {}\n- tool_profile: {tool_profile}\n- permission_mode: {permission_mode}\n- history_recording: {history_recording}\n- device: {device}",
        descriptor.id, descriptor.name, descriptor.path
    )
}

fn remote_skill_lines(skills: &Value) -> String {
    skills
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|skill| {
                    let field = |key: &str| skill[key].as_str().unwrap_or_default();
                    format!(
                        "- {}: {}: {}",
                        field("id"),
                        field("name"),
                        one_line(field("description"))
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn skills_for_structured(skills: Vec<crate::agent_context::SkillDescriptor>) -> Value {
    json!(skills
        .into_iter()
        .map(|d| json!({ "id": d.id, "name": d.name, "description": one_line(&d.description) }))
        .collect::<Vec<_>>())
}

const BOOTSTRAP_SKILL_LIMIT: usize = 50;

fn remote_skills_for_structured(skills: &Value) -> Value {
    let field = |skill: &Value, key: &str| skill[key].as_str().unwrap_or_default().to_string();
    json!(skills
        .as_array()
        .map(|items| {
            items
                .iter()
                .take(BOOTSTRAP_SKILL_LIMIT)
                .map(|skill| {
                    json!({
                        "id": field(skill, "id"),
                        "name": field(skill, "name"),
                        "description": one_line(&field(skill, "description")),
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default())
}

/// Appends the remote workspace sections in the same order as the local path.
/// Adds the remote rules to `sections[0]` (the system prompt). Returns the
/// `{ id, name, description }` skill projection for `structuredContent`.
fn append_remote_context_sections(
    sections: &mut Vec<BootstrapSection>,
    descriptor: &crate::mcp::gateway::WorkspaceDescriptor,
    probe: &Value,
    device: &str,
) -> Result<Value, Value> {
    let mut remote: Vec<BootstrapSection> =
        serde_json::from_value(probe.get("sections").cloned().unwrap_or_else(|| json!([])))
            .map_err(|error| {
                GatewayError::internal(
                    "PEER_INVALID_RESPONSE",
                    format!("Remote context sections are malformed: {error}"),
                )
                .to_rpc_error()
            })?;
    let rules = take_section(&mut remote, "workspace_rules")?;
    let mut instructions = take_section(&mut remote, "instructions")?;
    crate::tools::history::redact_text(&mut instructions.body);
    let skills = take_section(&mut remote, "skills")?;
    let planning = take_section(&mut remote, "planning")?;
    let history = take_section(&mut remote, "history")?;
    sections[0].body = format!("{}\n\n{}", sections[0].body, rules.body);
    sections.push(bootstrap_section(
        "workspace_info",
        "Workspace",
        workspace_info_body(
            descriptor,
            probe["tool_profile"].as_str().unwrap_or("compact"),
            probe["permission_mode"].as_str().unwrap_or("trusted"),
            probe["history_recording"].as_bool().unwrap_or(false),
            device,
        ),
    ));
    sections.push(instructions);
    sections.push(skills);
    sections.push(bootstrap_section("tools", "Tools", tools_section_body()));
    sections.push(planning);
    sections.push(history);
    Ok(remote_skills_for_structured(
        probe.get("skills").unwrap_or(&Value::Null),
    ))
}

/// Read-only bootstrap document. Resolves the workspace from the `workspace_id`
/// argument, then the session selection, else none. Never changes the session
/// selection: it uses `workspace_by_id` and the remote select probe only.
fn handle_agent_context_bootstrap(
    state: &GatewayState,
    lan: &LanFederationConfig,
    override_snap: Option<&AppSettings>,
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
    let mut degraded = false;
    let mut first_page_skills = json!([]);
    let mut execution_host = "local".to_string();

    let target = match scope_id.as_deref() {
        Some(raw) => match parse_workspace_scope(raw, &lan.device_id) {
            Ok(target) => Some(target),
            Err(error) if explicit.is_some() => return Err(error.to_rpc_error()),
            Err(_) => None,
        },
        None => None,
    };
    let resolved_local = match &target {
        Some(WorkspaceTarget::Local(local_id)) => {
            match state.workspace_by_id(probe_session, local_id) {
                Ok(request) => Some(request),
                Err(error) if explicit.is_some() => return Err(error.to_rpc_error()),
                Err(_) => None,
            }
        }
        _ => None,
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
                &format!("{} ({}, local)", lan.device_name, lan.device_id),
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
    } else if let Some(WorkspaceTarget::Remote {
        device_id,
        workspace_id,
    }) = target
    {
        let peer_unavailable = |error: &Value| {
            let detail = error["message"].as_str().unwrap_or("peer probe failed");
            GatewayError::internal(
                "PEER_UNAVAILABLE",
                format!("Remote workspace probe failed: {detail}"),
            )
            .to_rpc_error()
        };
        match forward_workspace_context(override_snap, probe_session, &device_id, &workspace_id) {
            Ok((descriptor, probe)) => {
                let peer_name = descriptor
                    .device
                    .as_ref()
                    .map(|d| d.device_name.clone())
                    .unwrap_or_else(|| device_id.clone());
                execution_host = format!("peer:{device_id} ({peer_name})");
                first_page_skills = append_remote_context_sections(
                    &mut sections,
                    &descriptor,
                    &probe,
                    &format!("{peer_name} ({device_id}, remote)"),
                )?;
                workspace = json!(descriptor);
            }
            Err(ContextProbeError::Failed(error)) => return Err(peer_unavailable(&error)),
            Err(ContextProbeError::Unsupported) => {
                let (descriptor, probe) = forward_workspace_select(
                    override_snap,
                    probe_session,
                    &device_id,
                    &workspace_id,
                )
                .map_err(|error| peer_unavailable(&error))?;
                degraded = true;
                let peer_name = descriptor
                    .device
                    .as_ref()
                    .map(|d| d.device_name.clone())
                    .unwrap_or_else(|| device_id.clone());
                execution_host = format!("peer:{device_id} ({peer_name})");
                let mut instructions = probe["agent_instructions"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                crate::tools::history::redact_text(&mut instructions);
                let skills = probe.get("skills").cloned().unwrap_or_else(|| json!([]));
                sections.push(bootstrap_section(
                    "workspace_info",
                    "Workspace",
                    workspace_info_body(
                        &descriptor,
                        probe["tool_profile"].as_str().unwrap_or("compact"),
                        probe["permission_mode"].as_str().unwrap_or("trusted"),
                        probe["history_recording"].as_bool().unwrap_or(false),
                        &format!("{peer_name} ({device_id}, remote)"),
                    ),
                ));
                sections.push(bootstrap_section(
                    "instructions",
                    "Configured Instructions",
                    instructions,
                ));
                sections.push(bootstrap_section(
                    "skills",
                    "Skills",
                    remote_skill_lines(&skills),
                ));
                sections.push(bootstrap_section("tools", "Tools", tools_section_body()));
                first_page_skills = remote_skills_for_structured(&skills);
                workspace = json!(descriptor);
            }
        }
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
        let listing = workspace_list_data(state, lan, override_snap)?;
        let lines = listing["workspaces"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        let device = item["device"]["device_name"].as_str().unwrap_or("local");
                        format!(
                            "- {}: {}: {device}",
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
        "degraded": degraded,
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
        federated_workspace_id: None,
        execution_host: Some(execution_host),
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
        federated_workspace_id: None,
        execution_host: Some("local".into()),
    }
}

fn handle_workspace_invoke(
    state: &GatewayState,
    lan: &LanFederationConfig,
    override_snap: Option<&AppSettings>,
    session_id: Option<&str>,
    request_id: &Value,
    args: &Value,
) -> Result<DispatchOutcome, Value> {
    let session_id = require_gateway_session(session_id)?;
    let raw_workspace_id = required_string(args, "workspace_id")?;
    let nested_name = required_string(args, "tool")?;
    if is_gateway_tool(nested_name) {
        return Err(GatewayError::invalid(
            "NESTED_GATEWAY_TOOL_NOT_ALLOWED",
            "workspace_invoke 只能调用普通 Workspace 工具，不能递归调用 workspace_* 或 device_list 工具。",
        )
        .to_rpc_error());
    }
    let target =
        parse_workspace_scope(raw_workspace_id, &lan.device_id).map_err(|e| e.to_rpc_error())?;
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

    match target {
        WorkspaceTarget::Local(local_id) => {
            let request = state
                .workspace_by_id(session_id, &local_id)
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
        WorkspaceTarget::Remote {
            device_id,
            workspace_id,
        } => {
            let qualified_id = format_remote_workspace_scope(&device_id, &workspace_id);
            run_remote_tool(RemoteToolCall {
                settings_override: override_snap,
                device_id: &device_id,
                workspace_id: &workspace_id,
                qualified_id,
                canonical_name,
                args: &nested_args,
                logical_session_id,
                request_id,
                tag_one_off_workspace: true,
            })
        }
    }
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
                federated_workspace_id: None,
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
            federated_workspace_id: None,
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
            federated_workspace_id: None,
            execution_host: Some(outcome.execution_host),
        },
        Err(error) => GatewayResponse {
            body: json!({ "jsonrpc": "2.0", "id": id, "error": error }),
            workspace: None,
            federated_workspace_id: None,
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

#[cfg(test)]
mod bootstrap_skill_tests {
    use super::*;

    #[test]
    fn remote_skills_keep_only_id_name_and_one_line_description() {
        let probe = json!([{
            "id": "skill-1",
            "name": "release",
            "description": "Ship the\n  release   build",
            "provider": "codex",
            "path": "/home/peer/skills/release/SKILL.md",
            "scope": "user"
        }]);
        let projected = remote_skills_for_structured(&probe);
        assert_eq!(
            projected,
            json!([{ "id": "skill-1", "name": "release", "description": "Ship the release build" }])
        );
        assert_eq!(remote_skills_for_structured(&json!(null)), json!([]));
    }

    fn remote_descriptor() -> crate::mcp::gateway::WorkspaceDescriptor {
        crate::mcp::gateway::WorkspaceDescriptor {
            id: "dev_b:ws".into(),
            name: "WS".into(),
            path: "/remote/ws".into(),
            qualified_name: None,
            device: None,
        }
    }

    fn probe_with(ids: &[&str]) -> Value {
        let sections = ids
            .iter()
            .map(|id| json!({ "id": id, "title": format!("T {id}"), "body": format!("body {id}") }))
            .collect::<Vec<_>>();
        json!({
            "tool_profile": "compact",
            "permission_mode": "readonly",
            "history_recording": true,
            "sections": sections,
            "skills": [{ "id": "s1", "name": "n1", "description": "d\n1", "path": "/x" }],
        })
    }

    #[test]
    fn remote_sections_follow_local_order_and_redact_instructions() {
        let mut probe = probe_with(&[
            "workspace_rules",
            "instructions",
            "skills",
            "planning",
            "history",
        ]);
        probe["sections"][1]["body"] = json!("Be careful. token=abc123secret end");
        let mut sections = vec![bootstrap_section(
            "system_prompt",
            "System Prompt",
            "gw".into(),
        )];
        let skills = append_remote_context_sections(
            &mut sections,
            &remote_descriptor(),
            &probe,
            "B (dev_b, remote)",
        )
        .expect("assembled");
        let ids = sections.iter().map(|s| s.id.as_str()).collect::<Vec<_>>();
        assert_eq!(
            ids,
            [
                "system_prompt",
                "workspace_info",
                "instructions",
                "skills",
                "tools",
                "planning",
                "history"
            ]
        );
        assert_eq!(sections[0].body, "gw\n\nbody workspace_rules");
        assert!(sections[1].body.contains("permission_mode: readonly"));
        assert!(
            !sections[2].body.contains("abc123secret"),
            "{}",
            sections[2].body
        );
        assert_eq!(sections[5].body, "body planning");
        assert_eq!(
            skills,
            json!([{ "id": "s1", "name": "n1", "description": "d 1" }])
        );
    }

    #[test]
    fn missing_remote_section_returns_internal_error_not_panic() {
        let probe = probe_with(&["workspace_rules", "instructions", "skills", "planning"]);
        let mut sections = vec![bootstrap_section(
            "system_prompt",
            "System Prompt",
            String::new(),
        )];
        let error =
            append_remote_context_sections(&mut sections, &remote_descriptor(), &probe, "d")
                .expect_err("history missing");
        assert_eq!(error["data"]["reason"], "BOOTSTRAP_SECTION_MISSING");
        let mut empty = Vec::new();
        let error = take_section(&mut empty, "skills").expect_err("missing");
        assert_eq!(error["data"]["reason"], "BOOTSTRAP_SECTION_MISSING");
    }

    #[test]
    fn remote_skills_projection_is_capped_at_fifty() {
        let many = (0..80)
            .map(|i| json!({ "id": format!("s{i}"), "name": "n", "description": "d" }))
            .collect::<Vec<_>>();
        let projected = remote_skills_for_structured(&json!(many));
        assert_eq!(projected.as_array().expect("array").len(), 50);
    }
}
