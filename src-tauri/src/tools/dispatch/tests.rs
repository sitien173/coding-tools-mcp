use serde_json::json;
use tempfile::tempdir;

use crate::tools::context::ToolContext;

use super::call_tool;

fn context() -> (tempfile::TempDir, tempfile::TempDir, ToolContext) {
    let workspace = tempdir().expect("workspace");
    let harness = tempdir().expect("harness");
    let ctx = ToolContext::for_test(workspace.path().to_path_buf(), harness.path().to_path_buf())
        .expect("context");
    (workspace, harness, ctx)
}

#[test]
fn tool_response_has_no_planning_context() {
    let (_workspace, _harness, ctx) = context();
    let output = call_tool(&ctx, "server_info", &json!({}));
    assert_eq!(output["ok"], true);
    assert!(output.get("planning_context").is_none());
}

#[test]
fn compact_normal_tool_response_omits_repeated_planning_context() {
    let (_workspace, _harness, ctx) = context();
    let ctx = ctx.with_tool_profile("compact");
    let output = call_tool(&ctx, "server_info", &json!({}));
    assert!(output.get("planning_context").is_none());
    assert!(output["context_audit"]["blocks"].is_array());
}

#[test]
fn removed_planning_and_task_lifecycle_tools_are_unknown() {
    let (_workspace, _harness, ctx) = context();
    for name in [
        "create_goal",
        "create_plan",
        "planning_manage",
        "start_task",
    ] {
        let output = call_tool(&ctx, name, &json!({}));
        assert_eq!(output["ok"], false, "{name} should be rejected");
    }
    let output = call_tool(&ctx, "task_manage", &json!({"action": "start"}));
    assert_eq!(output["error"]["code"], "INVALID_ARGUMENT");
}
