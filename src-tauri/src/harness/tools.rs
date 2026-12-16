use serde_json::{json, Value};

use crate::tools::workspace::{tool_ok, WorkspaceError};
use crate::tools::ToolContext;

use super::store::HarnessError;

pub const TOOL_NAMES: &[&str] = &[
    "harness_status",
    "operation_log",
    "project_state",
    "change_summary",
];

pub fn call(ctx: &ToolContext, name: &str, args: &Value) -> Result<Value, WorkspaceError> {
    let value = match name {
        "harness_status" => harness_status(ctx),
        "operation_log" => operation_log(ctx, args),
        "project_state" => project_state(ctx, args),
        "change_summary" => change_summary(ctx, args),
        _ => return Err(tool_error("INVALID_ARGUMENT", "Unknown harness tool")),
    }?;
    Ok(tool_ok(value))
}

fn harness_status(ctx: &ToolContext) -> Result<Value, WorkspaceError> {
    serde_json::to_value(ctx.harness.status())
        .map_err(|e| tool_error("SERIALIZE_FAILED", e.to_string()))
}

fn operation_log(ctx: &ToolContext, args: &Value) -> Result<Value, WorkspaceError> {
    let offset = args.get("cursor").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(50)
        .clamp(1, 200) as usize;
    let operations = ctx
        .harness
        .list_operations(offset, limit)
        .map_err(map_error)?;
    Ok(json!({
        "operations": operations,
        "next_cursor": offset + operations.len()
    }))
}

fn project_state(ctx: &ToolContext, args: &Value) -> Result<Value, WorkspaceError> {
    let max_files = args
        .get("max_files")
        .and_then(Value::as_u64)
        .unwrap_or(200)
        .max(1);
    let mut state =
        crate::tools::git::git_status(&ctx.workspace, &json!({"max_entries": max_files}))?;
    state["workspace_id"] = json!(ctx.harness.workspace_id());
    Ok(state)
}

fn change_summary(ctx: &ToolContext, args: &Value) -> Result<Value, WorkspaceError> {
    let change_id = args
        .get("change_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| tool_error("INVALID_ARGUMENT", "change_id is required"))?;
    if !is_valid_change_id(change_id) {
        return Err(tool_error("INVALID_ARGUMENT", "Invalid change_id format"));
    }
    let review =
        crate::review::review_summary(ctx.workspace.root(), change_id).ok_or_else(|| {
            tool_error(
                "CHANGE_NOT_FOUND",
                "Change review not found for this change_id",
            )
        })?;
    Ok(json!({"change_id": change_id, "review": review}))
}

fn is_valid_change_id(change_id: &str) -> bool {
    !change_id.is_empty()
        && change_id.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

fn map_error(error: HarnessError) -> WorkspaceError {
    tool_error(error.code(), error.to_string())
}

fn tool_error(code: &'static str, message: impl Into<String>) -> WorkspaceError {
    let category = match code {
        "INVALID_ARGUMENT" | "CHANGE_NOT_FOUND" => "validation",
        "STORE_UNAVAILABLE" | "STORE_IO_FAILED" | "STORE_SERIALIZE_FAILED" | "STORE_CORRUPT" => {
            "storage"
        }
        "WORKSPACE_UNAVAILABLE" => "runtime",
        _ => "permission",
    };
    WorkspaceError::Tool {
        code,
        message: message.into(),
        category,
        retryable: matches!(
            code,
            "STORE_UNAVAILABLE" | "STORE_IO_FAILED" | "WORKSPACE_UNAVAILABLE"
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use tempfile::tempdir;

    use super::*;

    fn context() -> (tempfile::TempDir, tempfile::TempDir, ToolContext) {
        let workspace = tempdir().expect("workspace");
        let harness_root = tempdir().expect("harness");
        fs::write(workspace.path().join("main.rs"), "fn main() {}\n").expect("file");
        let ctx = ToolContext::for_test(
            workspace.path().to_path_buf(),
            harness_root.path().to_path_buf(),
        )
        .expect("context");
        (workspace, harness_root, ctx)
    }

    #[test]
    fn change_summary_requires_a_known_change_id() {
        let (workspace, _harness_root, ctx) = context();
        let review = crate::review::create_patch_review(
            workspace.path(),
            "change-1234",
            None,
            "updated main.rs",
            &[(
                "main.rs".into(),
                "update".into(),
                "fn main() {}\n".into(),
                "fn main() { println!(\"ok\"); }\n".into(),
            )],
        )
        .expect("patch review");

        let summary = call(
            &ctx,
            "change_summary",
            &json!({"change_id": review.change_id}),
        )
        .expect("change_summary");
        assert_eq!(summary["change_id"], json!("change-1234"));
        assert_eq!(summary["review"]["id"], json!("change-1234"));

        assert!(call(&ctx, "change_summary", &json!({})).is_err());
        assert!(call(&ctx, "change_summary", &json!({"change_id": "../escape"})).is_err());
        let missing = call(&ctx, "change_summary", &json!({"change_id": "missing-1"}))
            .expect_err("missing change");
        assert_eq!(missing.to_error_value()["code"], "CHANGE_NOT_FOUND");
    }

    #[test]
    fn project_state_reports_git_status_without_task_fields() {
        let (_workspace, _harness_root, ctx) = context();
        let state = call(&ctx, "project_state", &json!({})).expect("project_state");
        assert_eq!(state["ok"], true);
        assert_eq!(state["workspace_id"], json!(ctx.harness.workspace_id()));
        assert!(state.get("task").is_none());
        assert!(state.get("active_task_id").is_none());
    }
}
