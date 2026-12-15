use serde_json::Value;

use crate::tools::workspace::WorkspaceError;
use crate::tools::ToolContext;

use super::history;

fn action<'a>(args: &'a Value, label: &str) -> Result<&'a str, WorkspaceError> {
    args.get("action")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| WorkspaceError::invalid_argument(format!("{label} action is required")))
}

pub fn history_manage(ctx: &ToolContext, args: &Value) -> Result<Value, WorkspaceError> {
    match action(args, "history")? {
        "bootstrap" => history::bootstrap(ctx, args),
        "checkpoint" => history::checkpoint(ctx, args),
        "validate" => history::validate(ctx, args),
        "search" => history::search(ctx, args),
        "read" => history::read(ctx, args),
        other => Err(WorkspaceError::invalid_argument(format!(
            "Unknown history action: {other}"
        ))),
    }
}

pub fn task_manage(ctx: &ToolContext, args: &Value) -> Result<Value, WorkspaceError> {
    let tool_name = match action(args, "task")? {
        "status" => "harness_status",
        "operation_log" => "operation_log",
        "project_state" => "project_state",
        "change_summary" => "change_summary",
        other => {
            return Err(WorkspaceError::invalid_argument(format!(
                "Unknown task action: {other}"
            )))
        }
    };
    crate::harness::tools::call(ctx, tool_name, args)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn context() -> (tempfile::TempDir, tempfile::TempDir, ToolContext) {
        let workspace = tempfile::tempdir().expect("workspace");
        let harness = tempfile::tempdir().expect("harness");
        let ctx =
            ToolContext::for_test(workspace.path().to_path_buf(), harness.path().to_path_buf())
                .expect("context");
        (workspace, harness, ctx)
    }

    #[test]
    fn task_manager_routes_read_only_status_action() {
        let (_workspace, _harness, ctx) = context();
        let status = task_manage(&ctx, &json!({"action":"status"})).expect("status");
        assert_eq!(status["ok"], true);
    }

    #[test]
    fn managers_reject_unknown_actions() {
        let (_workspace, _harness, ctx) = context();
        let error = task_manage(&ctx, &json!({"action":"explode"})).expect_err("invalid");
        let value = error.to_error_value();
        assert_eq!(value["code"], "INVALID_ARGUMENT");
        assert_eq!(value["recovery"]["action"], "fix_input");
    }
}
