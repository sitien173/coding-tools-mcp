use std::fs;

use axum::http::HeaderMap;
use serde_json::{json, Value};

use super::*;
use crate::mcp::server::handle_gateway_request;
use crate::settings::AppSettings;
use crate::tools::call_tool;
use crate::workspace::WorkspaceProfile;

fn gateway_fixture() -> (tempfile::TempDir, tempfile::TempDir, GatewayState) {
    let first = tempfile::tempdir().expect("workspace a");
    let second = tempfile::tempdir().expect("workspace b");
    fs::write(first.path().join("marker.txt"), "ONLY-A").expect("marker a");
    fs::write(second.path().join("marker.txt"), "ONLY-B").expect("marker b");

    let mut a = WorkspaceProfile::new(
        first.path().display().to_string(),
        Some("Workspace A".into()),
    );
    a.id = "workspace-a".into();
    let mut b = WorkspaceProfile::new(
        second.path().display().to_string(),
        Some("Workspace B".into()),
    );
    b.id = "workspace-b".into();

    let settings = AppSettings {
        global_permission_mode: "dangerous".into(),
        global_allowed_commands: "git".into(),
        ..AppSettings::default()
    };
    let state = GatewayState::for_test_profiles(vec![a, b], settings);
    (first, second, state)
}

fn rpc_tool(state: &GatewayState, session: &str, name: &str, arguments: Value) -> Value {
    state.sessions.register_for_test(session);
    handle_gateway_request(
        state,
        Some(session),
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": name, "arguments": arguments }
        }),
    )
    .body
}

fn structured(response: &Value) -> &Value {
    &response["result"]["structuredContent"]
}

#[test]
fn computer_tools_have_no_workspace_fallback_and_deny_unapproved_capture() {
    let (_first, _second, state) = gateway_fixture();
    let listing = handle_gateway_request(
        &state,
        None,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} }),
    )
    .body;
    let tools = listing["result"]["tools"].as_array().expect("tools");
    assert!(tools.iter().any(|tool| tool["name"] == "computer_session"));
    assert!(tools.iter().any(|tool| tool["name"] == "computer_observe"));

    let rejected = rpc_tool(
        &state,
        "computer-test-unapproved",
        "computer_observe",
        json!({ "action": "screenshot" }),
    );
    assert_eq!(rejected["result"]["isError"], true);
    assert!(rejected["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("COMPUTER_NOT_APPROVED"));
    assert!(rejected["result"]["structuredContent"]
        .get("base64")
        .is_none());
}

#[test]
fn client_provided_metadata_session_cannot_authorize_computer() {
    let (_first, _second, state) = gateway_fixture();
    state.sessions.ensure_host_session("client-chosen-session");
    let response = handle_gateway_request(
        &state,
        Some("client-chosen-session"),
        &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "computer_session", "arguments": { "action": "request" } } }),
    )
    .body;
    assert_eq!(response["result"]["isError"], true);
    assert_eq!(structured(&response)["error"], "COMPUTER_SESSION_REQUIRED");
}

#[test]
fn session_scopes_do_not_cross_talk() {
    let sessions = GatewaySessionStore::default();
    sessions.register_for_test("chat-a");
    sessions.register_for_test("chat-b");
    sessions.select("chat-a", "workspace-a".into());
    sessions.select("chat-b", "workspace-b".into());

    assert_eq!(
        sessions.current("chat-a").active_workspace_id.as_deref(),
        Some("workspace-a")
    );
    assert_eq!(
        sessions.current("chat-b").active_workspace_id.as_deref(),
        Some("workspace-b")
    );
}

#[test]
fn stale_workspace_selection_is_cleared_without_invalidating_session() {
    let (_a, _b, state) = gateway_fixture();
    state.sessions.register_for_test("chat-a");
    assert!(state.sessions.select("chat-a", "deleted-workspace".into()));

    let error = match state.active_workspace("chat-a") {
        Ok(_) => panic!("missing workspace must fail"),
        Err(error) => error,
    };
    assert_eq!(error.code, "WORKSPACE_NOT_FOUND");
    assert!(state.sessions.contains("chat-a"));
    assert!(state
        .sessions
        .current("chat-a")
        .active_workspace_id
        .is_none());

    let current = rpc_tool(&state, "chat-a", "workspace_current", json!({}));
    assert_eq!(structured(&current)["selected"], false);
    assert!(state.sessions.contains("chat-a"));
}

#[test]
fn request_scoped_workspace_id_survives_transport_session_churn() {
    let (_a, _b, state) = gateway_fixture();
    let first = rpc_tool(
        &state,
        "transport-a",
        "read_file",
        json!({ "workspace_id": "workspace-a", "path": "marker.txt" }),
    );
    let second = rpc_tool(
        &state,
        "transport-b",
        "read_file",
        json!({ "workspace_id": "workspace-a", "path": "marker.txt" }),
    );

    assert_eq!(structured(&first)["content"], "ONLY-A");
    assert_eq!(structured(&second)["content"], "ONLY-A");
    assert!(state
        .sessions
        .current("transport-a")
        .active_workspace_id
        .is_none());
    assert!(state
        .sessions
        .current("transport-b")
        .active_workspace_id
        .is_none());
}

#[test]
fn request_scoped_workspace_id_cannot_be_redirected_by_absolute_path() {
    let (_a, b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "transport-a",
        "read_file",
        json!({
            "workspace_id": "workspace-a",
            "path": b.path().join("marker.txt").display().to_string()
        }),
    );

    assert_eq!(structured(&response)["ok"], false);
}

#[test]
fn invalid_session_ids_are_rejected_instead_of_persisted() {
    let headers = HeaderMap::new();
    let too_long = "s".repeat(MAX_SESSION_ID_BYTES + 1);
    let long_body = json!({
        "params": { "_meta": { "openai/session": too_long } }
    });
    assert_eq!(session_id_from_request(&headers, &long_body), None);

    let control_body = json!({
        "params": { "_meta": { "openai/session": "chat\nunsafe" } }
    });
    assert_eq!(session_id_from_request(&headers, &control_body), None);
}

#[test]
fn unknown_session_ids_fail_closed_without_creating_a_scope() {
    let (_a, _b, state) = gateway_fixture();
    let response = handle_gateway_request(
        &state,
        Some("forged-session"),
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "workspace_current", "arguments": {} }
        }),
    );

    assert_eq!(
        response.body["error"]["data"]["reason"],
        "MCP_SESSION_INVALID"
    );
    assert_eq!(state.sessions.active_session_count(), 0);
}

#[test]
fn session_id_prefers_mcp_header() {
    let mut headers = HeaderMap::new();
    headers.insert(
        MCP_SESSION_HEADER,
        "header-session".parse().expect("header"),
    );
    let body = json!({
        "params": { "_meta": { "openai/session": "meta-session" } }
    });

    assert_eq!(
        session_id_from_request(&headers, &body).as_deref(),
        Some("header-session")
    );
}

#[test]
fn project_tool_fails_closed_without_workspace_selection() {
    let (_a, _b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "chat-a",
        "read_file",
        json!({ "path": "marker.txt" }),
    );

    assert_eq!(
        response["error"]["data"]["reason"],
        "WORKSPACE_NOT_SELECTED"
    );
}

#[test]
fn two_chat_sessions_read_only_their_selected_workspaces() {
    let (_a, _b, state) = gateway_fixture();
    rpc_tool(
        &state,
        "chat-a",
        "workspace_select",
        json!({ "workspace_id": "workspace-a" }),
    );
    rpc_tool(
        &state,
        "chat-b",
        "workspace_select",
        json!({ "workspace_id": "workspace-b" }),
    );

    let read_a = rpc_tool(
        &state,
        "chat-a",
        "read_file",
        json!({ "path": "marker.txt" }),
    );
    let read_b = rpc_tool(
        &state,
        "chat-b",
        "read_file",
        json!({ "path": "marker.txt" }),
    );
    assert_eq!(structured(&read_a)["content"], "ONLY-A");
    assert_eq!(structured(&read_b)["content"], "ONLY-B");
    assert_eq!(
        state
            .sessions
            .current("chat-a")
            .active_workspace_id
            .as_deref(),
        Some("workspace-a")
    );
    assert_eq!(
        state
            .sessions
            .current("chat-b")
            .active_workspace_id
            .as_deref(),
        Some("workspace-b")
    );
}

#[test]
fn captured_request_context_does_not_change_when_session_switches_workspace() {
    let (_a, _b, state) = gateway_fixture();
    state.sessions.register_for_test("chat-a");
    let captured = state
        .select_workspace("chat-a", "workspace-a")
        .expect("capture workspace a");
    state
        .select_workspace("chat-a", "workspace-b")
        .expect("switch session to workspace b");

    let read = call_tool(
        captured.tools.as_ref(),
        "read_file",
        &json!({ "path": "marker.txt" }),
    );
    assert_eq!(read["content"], "ONLY-A");
    assert_eq!(captured.workspace_id, "workspace-a");
    assert_eq!(captured.session_id, "chat-a");
    assert_eq!(
        state
            .sessions
            .current("chat-a")
            .active_workspace_id
            .as_deref(),
        Some("workspace-b")
    );
}

#[test]
fn workspace_invoke_is_one_off_and_does_not_mutate_active_workspace() {
    let (_a, _b, state) = gateway_fixture();
    rpc_tool(
        &state,
        "chat-a",
        "workspace_select",
        json!({ "workspace_id": "workspace-a" }),
    );

    let invoked = rpc_tool(
        &state,
        "chat-a",
        "workspace_invoke",
        json!({
            "workspace_id": "workspace-b",
            "tool": "read_file",
            "arguments": { "path": "marker.txt" }
        }),
    );
    assert_eq!(structured(&invoked)["content"], "ONLY-B");
    assert_eq!(
        structured(&invoked)["gateway_workspace"]["active_workspace_changed"],
        false
    );

    let current = rpc_tool(&state, "chat-a", "workspace_current", json!({}));
    assert_eq!(structured(&current)["workspace"]["id"], "workspace-a");
}

#[test]
fn absolute_path_cannot_escape_selected_workspace() {
    let (a, b, state) = gateway_fixture();
    rpc_tool(
        &state,
        "chat-a",
        "workspace_select",
        json!({ "workspace_id": "workspace-a" }),
    );
    let outside = b.path().join("marker.txt");
    let response = rpc_tool(
        &state,
        "chat-a",
        "read_file",
        json!({ "path": outside.display().to_string() }),
    );

    assert_eq!(structured(&response)["ok"], false);
    assert_ne!(a.path(), b.path());
}

#[test]
fn command_output_ref_is_scoped_to_workspace_session_store() {
    let (_a, _b, state) = gateway_fixture();
    state.sessions.register_for_test("chat-a");
    state.sessions.register_for_test("chat-b");
    let a = state
        .workspace_by_id("chat-a", "workspace-a")
        .expect("workspace a context");
    let b = state
        .workspace_by_id("chat-b", "workspace-b")
        .expect("workspace b context");

    let command = call_tool(
        a.tools.as_ref(),
        "exec_command",
        &json!({
            "cmd": "git --version",
            "yield_time_ms": 5000,
            "max_output_bytes": 4096
        }),
    );
    assert_eq!(command["ok"], true, "{command}");
    let output_ref = command["output_refs"]["stdout"]
        .as_str()
        .expect("stdout output_ref");

    let cross_read = call_tool(
        b.tools.as_ref(),
        "read_output",
        &json!({ "output_ref": output_ref }),
    );
    assert_eq!(cross_read["ok"], false, "{cross_read}");
    assert_eq!(
        cross_read["error"]["code"], "SESSION_NOT_FOUND",
        "{cross_read}"
    );
}

#[test]
fn server_info_reports_gateway_session_and_active_workspace() {
    let (_a, _b, state) = gateway_fixture();
    rpc_tool(
        &state,
        "chat-a",
        "workspace_select",
        json!({ "workspace_id": "workspace-a" }),
    );

    let response = rpc_tool(&state, "chat-a", "server_info", json!({}));
    let gateway = &structured(&response)["gateway"];
    assert_eq!(gateway["mode"], "global-multi-workspace");
    assert_eq!(gateway["session_id"], "chat-a");
    assert_eq!(gateway["active_workspace"]["id"], "workspace-a");
    assert_eq!(gateway["active_session_count"], 1);
}

const BOOTSTRAP_TOOL: &str = "agent_context_bootstrap";

fn bootstrap_text(response: &Value) -> &str {
    response["result"]["content"][0]["text"]
        .as_str()
        .expect("bootstrap content text")
}

fn bootstrap_sections(response: &Value) -> Vec<String> {
    structured(response)["sections"]
        .as_array()
        .expect("sections")
        .iter()
        .map(|v| v.as_str().expect("section id").to_string())
        .collect()
}

/// Split `content[0].text` into the page text and the footer line.
fn split_footer(text: &str) -> (&str, &str) {
    text.rsplit_once('\n').expect("footer separator")
}

fn read_all_pages(state: &GatewayState, session: &str, workspace_id: Option<&str>) -> String {
    let mut joined = String::new();
    let mut cursor = 0u64;
    loop {
        let mut args = json!({ "cursor": cursor, "max_bytes": 1024 });
        if let Some(id) = workspace_id {
            args["workspace_id"] = json!(id);
        }
        let response = rpc_tool(state, session, BOOTSTRAP_TOOL, args);
        let (page, _) = split_footer(bootstrap_text(&response));
        joined.push_str(page);
        match structured(&response)["next_cursor"].as_u64() {
            Some(next) => cursor = next,
            None => return joined,
        }
    }
}

#[test]
fn tools_list_exposes_read_only_agent_context_bootstrap() {
    let (_a, _b, state) = gateway_fixture();
    let listing = handle_gateway_request(
        &state,
        None,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} }),
    )
    .body;
    let tools = listing["result"]["tools"].as_array().expect("tools");
    let tool = tools
        .iter()
        .find(|tool| tool["name"] == BOOTSTRAP_TOOL)
        .expect("agent_context_bootstrap listed");
    assert_eq!(tool["annotations"]["readOnlyHint"], true);
}

#[test]
fn bootstrap_with_workspace_id_returns_full_document() {
    let (_a, _b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "max_bytes": 1_000_000 }),
    );
    let data = structured(&response);
    assert_eq!(
        bootstrap_sections(&response),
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
    assert_eq!(data["degraded"], false);
    assert_eq!(data["workspace"]["id"], "workspace-a");
    assert!(data["skills"].is_array());
}

#[test]
fn bootstrap_without_workspace_returns_general_document() {
    let (_a, _b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "max_bytes": 1_000_000 }),
    );
    assert_eq!(
        bootstrap_sections(&response),
        [
            "system_prompt",
            "instructions",
            "skills",
            "tools",
            "workspaces"
        ]
    );
    assert!(structured(&response)["workspace"].is_null());
    // Global home context can push the workspace list past the first page.
    let text = read_all_pages(&state, "chat-a", None);
    assert!(text.contains("workspace-a"));
    assert!(text.contains("workspace-b"));
}

#[test]
fn get_skill_without_workspace_searches_global_skills() {
    let (_a, _b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "chat-a",
        "get_skill",
        json!({ "name": "no-such-global-skill-7f3a" }),
    );
    assert!(response["error"].is_null(), "response: {response}");
    assert_eq!(
        structured(&response)["error"]["code"],
        "SKILL_NOT_FOUND",
        "response: {response}"
    );

    let other = rpc_tool(
        &state,
        "chat-a",
        "read_file",
        json!({ "path": "README.md" }),
    );
    assert_eq!(other["error"]["data"]["reason"], "WORKSPACE_NOT_SELECTED");
}

#[test]
fn bootstrap_uses_session_selection_when_no_workspace_id() {
    let (_a, _b, state) = gateway_fixture();
    rpc_tool(
        &state,
        "chat-b",
        "workspace_select",
        json!({ "workspace_id": "workspace-b" }),
    );
    let response = rpc_tool(&state, "chat-b", BOOTSTRAP_TOOL, json!({}));
    assert_eq!(structured(&response)["workspace"]["id"], "workspace-b");
}

#[test]
fn bootstrap_unknown_workspace_returns_workspace_not_found() {
    let (_a, _b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "missing-workspace" }),
    );
    assert_eq!(response["error"]["data"]["reason"], "WORKSPACE_NOT_FOUND");
}

#[test]
fn bootstrap_with_explicit_workspace_id_keeps_session_selection() {
    let (_a, _b, state) = gateway_fixture();
    rpc_tool(
        &state,
        "chat-a",
        "workspace_select",
        json!({ "workspace_id": "workspace-a" }),
    );
    rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-b" }),
    );
    assert_eq!(
        state
            .sessions
            .current("chat-a")
            .active_workspace_id
            .as_deref(),
        Some("workspace-a")
    );

    rpc_tool(
        &state,
        "chat-fresh",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-b" }),
    );
    assert!(state
        .sessions
        .current("chat-fresh")
        .active_workspace_id
        .is_none());
}

#[test]
fn bootstrap_paging_matches_single_read_and_rejects_bad_input() {
    let (_a, _b, state) = gateway_fixture();
    let whole = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "max_bytes": 1_000_000 }),
    );
    let (whole_text, _) = split_footer(bootstrap_text(&whole));
    let joined = read_all_pages(&state, "chat-a", Some("workspace-a"));
    // Global home context can make the document larger than one max page.
    if structured(&whole)["next_cursor"].is_null() {
        assert_eq!(joined, whole_text);
    } else {
        assert!(joined.starts_with(whole_text));
    }

    let first = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "max_bytes": 1024 }),
    );
    assert!(structured(&first)["next_cursor"].is_u64());

    let stale = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "expected_hash": "sha256:wrong" }),
    );
    assert_eq!(stale["error"]["data"]["reason"], "CONTEXT_CHANGED");
    assert_eq!(
        stale["error"]["data"]["content_hash"],
        structured(&whole)["content_hash"]
    );

    let bad = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "cursor": 99_999_999 }),
    );
    assert_eq!(bad["error"]["data"]["reason"], "INVALID_CURSOR");
}

#[test]
fn bootstrap_result_has_footer_and_no_page_text_in_structured_content() {
    let (_a, _b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "max_bytes": 1024 }),
    );
    let (page, footer) = split_footer(bootstrap_text(&response));
    let data = structured(&response);
    assert!(footer.starts_with("next_cursor: "), "{footer}");
    assert!(footer.contains("content_hash: "), "{footer}");
    assert!(footer.ends_with(data["content_hash"].as_str().expect("hash")));
    for key in ["text", "page", "content", "document"] {
        assert!(data.get(key).is_none(), "unexpected structured key {key}");
    }
    assert!(!data.to_string().contains(page));
    assert_eq!(data["cursor"], 0);
    assert!(data["total_bytes"].as_u64().expect("total") > 1024);
}

#[test]
fn get_skill_is_callable_through_the_gateway() {
    let (_a, _b, state) = gateway_fixture();
    let response = rpc_tool(
        &state,
        "chat-a",
        "get_skill",
        json!({ "workspace_id": "workspace-a", "name": "no-such-skill" }),
    );
    assert!(response.get("error").is_none(), "{response}");
    assert_eq!(structured(&response)["ok"], false, "{response}");
    assert_eq!(
        structured(&response)["error"]["code"],
        "SKILL_NOT_FOUND",
        "{response}"
    );
}

#[test]
fn initialize_instructions_tell_clients_to_call_bootstrap_once() {
    let (_a, _b, state) = gateway_fixture();
    let initialized = handle_gateway_request(
        &state,
        None,
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } }),
    )
    .body;
    let instructions = initialized["result"]["instructions"]
        .as_str()
        .expect("instructions");
    let sentence = "Before your first answer in each conversation, call agent_context_bootstrap and read every page until next_cursor is null.";
    assert_eq!(instructions.matches(sentence).count(), 1);
    assert!(instructions.contains(&format!("review_url. {sentence} For a workspace where")));
}

#[test]
fn bootstrap_max_bytes_limit_bounds_page_for_large_document() {
    let (first, _b, state) = gateway_fixture();
    fs::write(first.path().join("AGENTS.md"), "rule line\n".repeat(6_000)).expect("agents file");
    let whole = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "max_bytes": 1_000_000 }),
    );
    assert!(
        structured(&whole)["total_bytes"].as_u64().expect("total") > 28 * 1024,
        "fixture document must exceed 28 KiB"
    );
    let response = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "max_bytes": 28672 }),
    );
    let text = bootstrap_text(&response);
    let (page, footer) = split_footer(text);
    let footer_len = text.len() - page.len();
    assert!(
        text.len() <= 28672 + footer_len,
        "{} bytes, footer {}",
        text.len(),
        footer.len()
    );
    assert!(page.len() <= 28672);
    assert!(structured(&response)["next_cursor"].is_u64());
}

#[test]
fn bootstrap_local_skills_are_capped_at_fifty() {
    let (first, _b, state) = gateway_fixture();
    for i in 0..60 {
        let dir = first.path().join(format!(".agents/skills/skill-{i:02}"));
        fs::create_dir_all(&dir).expect("skill dir");
        fs::write(
            dir.join("SKILL.md"),
            format!("---\nname: skill-{i:02}\ndescription: Test skill {i}\n---\nBody\n"),
        )
        .expect("skill file");
    }
    let response = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "workspace-a", "max_bytes": 1_000_000 }),
    );
    let skills = structured(&response)["skills"].as_array().expect("skills");
    assert_eq!(skills.len(), 50, "{response}");
    for skill in skills {
        let keys = skill
            .as_object()
            .expect("object")
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(keys.len(), 3, "{keys:?}");
    }
}

#[test]
fn bootstrap_unpaired_remote_workspace_returns_peer_unavailable_and_keeps_selection() {
    let (_a, _b, state) = gateway_fixture();
    rpc_tool(
        &state,
        "chat-a",
        "workspace_select",
        json!({ "workspace_id": "workspace-a" }),
    );
    let response = rpc_tool(
        &state,
        "chat-a",
        BOOTSTRAP_TOOL,
        json!({ "workspace_id": "dev_unpaired:remote-ws" }),
    );
    assert_eq!(
        response["error"]["data"]["reason"], "PEER_UNAVAILABLE",
        "{response}"
    );
    assert_eq!(
        state
            .sessions
            .current("chat-a")
            .active_workspace_id
            .as_deref(),
        Some("workspace-a")
    );
}
