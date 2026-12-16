use std::fs;

use coding_tools_mcp_desktop_lib::tools::{call_tool, ToolContext};
use serde_json::json;

#[test]
fn dry_run_preflight_works_without_task() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let workspace = temp.path().join("workspace");
    fs::create_dir_all(workspace.join("src")).expect("create workspace");
    fs::write(workspace.join("src/probe.txt"), "initial content\n").expect("write file");
    let ctx =
        ToolContext::for_test(workspace, temp.path().join("harness")).expect("create context");

    let result = call_tool(
        &ctx,
        "apply_patch",
        &json!({
            "dry_run": true,
            "patch": "--- a/src/probe.txt\n+++ b/src/probe.txt\n@@\n-initial content\n+preflight content\n"
        }),
    );

    assert_eq!(result["ok"], true);
    assert_eq!(result["preflight"], true);
    assert_eq!(result["harness_mode"], "standalone");
    assert_eq!(
        fs::read_to_string(temp.path().join("workspace/src/probe.txt")).unwrap(),
        "initial content\n"
    );
}

#[test]
fn codex_patch_supports_add_file_dry_run_and_apply() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let workspace = temp.path().join("workspace");
    fs::create_dir_all(&workspace).expect("create workspace");
    let ctx = ToolContext::for_test(workspace.clone(), temp.path().join("harness"))
        .expect("create context");
    let patch = "*** Begin Patch\n*** Add File: probe.txt\n+probe-v2\n*** End Patch\n";

    let dry_run = call_tool(
        &ctx,
        "apply_patch",
        &json!({"patch": patch, "dry_run": true}),
    );
    assert_eq!(dry_run["ok"], true);
    assert_eq!(dry_run["dry_run"], true);
    assert!(dry_run["affected_files"]
        .as_array()
        .expect("affected files")
        .iter()
        .any(|file| file["path"] == "probe.txt" && file["operation"] == "add"));
    assert!(!workspace.join("probe.txt").exists());

    let applied = call_tool(&ctx, "apply_patch", &json!({"patch": patch}));
    assert_eq!(applied["ok"], true);
    assert_eq!(
        fs::read_to_string(workspace.join("probe.txt")).expect("read added file"),
        "probe-v2\n"
    );
}

#[test]
fn normal_patch_works_without_task_and_keeps_undo() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let workspace = temp.path().join("workspace");
    fs::create_dir_all(workspace.join("src")).expect("create workspace");
    fs::write(workspace.join("src/probe.txt"), "initial content\n").expect("write file");
    let ctx = ToolContext::for_test(workspace.clone(), temp.path().join("harness"))
        .expect("create context");

    let result = call_tool(
        &ctx,
        "apply_patch",
        &json!({
            "patch": "--- a/src/probe.txt\n+++ b/src/probe.txt\n@@\n-initial content\n+modified\n"
        }),
    );

    assert_eq!(result["ok"], true);
    assert_eq!(result["harness_mode"], "standalone");
    assert!(!result
        .as_object()
        .unwrap()
        .contains_key("pre_change_snapshot_id"));
    assert_eq!(
        fs::read_to_string(workspace.join("src/probe.txt")).unwrap(),
        "modified\n"
    );

    let log = call_tool(&ctx, "operation_log", &json!({}));
    assert_eq!(log["ok"], true);
    assert!(log["operations"]
        .as_array()
        .expect("operation log")
        .iter()
        .any(|operation| operation["tool"] == "apply_patch"));
}

#[test]
fn exec_command_does_not_return_task_gate_error_without_task() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let workspace = temp.path().join("workspace");
    fs::create_dir_all(&workspace).expect("create workspace");
    let ctx =
        ToolContext::for_test(workspace, temp.path().join("harness")).expect("create context");

    let result = call_tool(
        &ctx,
        "exec_command",
        &json!({"cmd": "git status", "filesystem_scope": "workspace"}),
    );

    assert_ne!(result["error"]["code"], "TASK_STATE_REQUIRED");
    assert_eq!(result["harness_mode"], "standalone");
    assert_eq!(result["execution_mode"], "direct");
    assert_eq!(result["command"], "git status");
    assert_eq!(result["status"], "exited");
    assert!(result["exit_code"].is_i64() || result["exit_code"].is_u64());
    assert!(result["duration_ms"].is_u64());
    assert_eq!(result["duration_ms"], result["elapsed_ms"]);
    assert_eq!(result["next_actions"], json!([]));
    assert!(result["recovery_hint"].is_string());
    assert!(!result
        .as_object()
        .unwrap()
        .contains_key("pre_change_snapshot_id"));
}

#[test]
fn exec_error_without_task_does_not_suggest_starting_task() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let workspace = temp.path().join("workspace");
    fs::create_dir_all(&workspace).expect("create workspace");
    let ctx =
        ToolContext::for_test(workspace, temp.path().join("harness")).expect("create context");

    let result = call_tool(
        &ctx,
        "exec_command",
        &json!({"cmd": "python -c \"import sys; sys.exit(1)\""}),
    );

    assert_eq!(result["harness_mode"], "standalone");
    assert_eq!(result["next_actions"], json!([]));
    assert!(result["recovery_hint"].is_string());
    if let Some(actions) = result["harness"]["next_actions"].as_array() {
        assert!(!actions.iter().any(|action| action == "start_task"));
    }
}

#[test]
fn workspace_allows_exec_during_transition() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let workspace = temp.path().join("workspace");
    fs::create_dir_all(&workspace).expect("create workspace");
    let ctx =
        ToolContext::for_test(workspace, temp.path().join("harness")).expect("create context");

    let result = call_tool(&ctx, "exec_command", &json!({"cmd": "python --version"}));

    assert_ne!(result["error"]["code"], "EXEC_SANDBOX_UNAVAILABLE");
    assert_eq!(result["execution_mode"], "direct");
    assert_eq!(result["filesystem_scope"], "workspace");
    assert_eq!(result["sandbox_enforced"], false);
}

#[test]
fn tool_list_includes_project_state_and_change_summary() {
    let tools = coding_tools_mcp_desktop_lib::tools::list_tools_for_profile("advanced");
    let names = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect::<Vec<_>>();
    for expected in ["project_state", "change_summary"] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }
    for removed in [
        "start_task",
        "task_context",
        "list_task_events",
        "create_goal",
    ] {
        assert!(
            !names.contains(&removed),
            "should not include tool {removed}"
        );
    }
    assert!(!names.contains(&"undo_last_patch"));
}
