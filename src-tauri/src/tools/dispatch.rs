//! Unified MCP tool execution pipeline (`call_tool`).

use serde_json::{json, Value};

mod cwd;
mod gates;
mod ledger;
mod routing;
#[cfg(test)]
mod tests;

pub use cwd::{check_exec_environment, get_default_cwd, server_info, set_default_cwd};

use crate::harness::OperationRecordInput;
use crate::tools::context::ToolContext;
use crate::tools::policy::validate_tool_arguments_for_workspace;
use crate::tools::workspace::tool_err;
use cwd::apply_default_cwd;
use gates::policy_tool_err;
use ledger::{attach_harness_status, attach_recovery_guidance, attach_standalone_metadata};

/// **Single tool execution entry point**. MCP `tools/call` must call only this function.
/// Policy validation, dispatch, and error formatting are unified here; transport layers must not duplicate pre-checks.
pub fn call_tool(ctx: &ToolContext, name: &str, args: &Value) -> Value {
    let effective_args = apply_default_cwd(ctx, name, args);
    if let Some(output) = policy_stage(ctx, name, &effective_args) {
        return output;
    }
    if let Some(output) = harness_tool_stage(ctx, name, args) {
        return output;
    }
    let operation_id = begin_operation_tracking(ctx, name, args);
    let command_snapshot = (name == "exec_command")
        .then(|| crate::review::capture_exec_before_snapshot(ctx.workspace.root()))
        .flatten();

    let result = routing::execute_tool(ctx, name, &effective_args, operation_id.as_deref());
    let mut output = match result {
        Ok(v) => v,
        Err(e) => tool_err(e),
    };
    enrich_execution_output(ctx, name, operation_id.as_deref(), &mut output);
    attach_exec_snapshot_review(
        ctx,
        command_snapshot,
        operation_id.as_deref(),
        &effective_args,
        &mut output,
    );
    finish_operation_tracking(ctx, name, args, operation_id.as_deref(), &output);
    output
}

fn attach_exec_snapshot_review(
    ctx: &ToolContext,
    before_snapshot: Option<crate::review::ExecBeforeSnapshot>,
    operation_id: Option<&str>,
    effective_args: &Value,
    output: &mut Value,
) {
    let command_succeeded = output.get("ok").and_then(Value::as_bool) == Some(true);
    let (Some(before), Some(object)) = (before_snapshot, output.as_object_mut()) else {
        return;
    };
    if !command_succeeded {
        return;
    }
    let change_id = uuid::Uuid::new_v4().simple().to_string();
    let session_id = effective_args
        .get("_review_session_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Ok(Some(link)) = crate::review::finalize_exec_snapshot_review(
        ctx.workspace.root(),
        before,
        &change_id,
        operation_id,
        session_id,
        "exec_command workspace changes",
    ) {
        object.insert("change_id".into(), Value::String(change_id));
        if let Some(url) = crate::tools::patch::build_review_url(&link.change_id, &link.token) {
            object.insert("review_url".into(), Value::String(url));
        }
    }
}

fn policy_stage(ctx: &ToolContext, name: &str, effective_args: &Value) -> Option<Value> {
    let error = validate_tool_arguments_for_workspace(
        name,
        effective_args,
        &ctx.policy,
        Some(&ctx.workspace),
    )
    .err()?;
    Some(policy_tool_err(error))
}

fn harness_tool_stage(ctx: &ToolContext, name: &str, args: &Value) -> Option<Value> {
    if !crate::harness::tools::TOOL_NAMES.contains(&name) {
        return None;
    }
    Some(match crate::harness::tools::call(ctx, name, args) {
        Ok(value) => value,
        Err(error) => attach_harness_status(ctx, tool_err(error), false),
    })
}

fn begin_operation_tracking(ctx: &ToolContext, name: &str, args: &Value) -> Option<String> {
    should_log_operation(name)
        .then(|| {
            ctx.harness.record_operation(OperationRecordInput {
                operation_id: None,
                tool: name.to_string(),
                kind: "started".into(),
                input_summary: json!({"arguments_present": !args.is_null()}),
                result_summary: json!({"ok": true}),
            })
        })
        .and_then(Result::ok)
        .map(|operation| operation.id)
}

fn enrich_execution_output(
    ctx: &ToolContext,
    name: &str,
    operation_id: Option<&str>,
    output: &mut Value,
) {
    if standalone_operation(name) && output.get("ok") == Some(&Value::Bool(true)) {
        attach_standalone_metadata(
            output,
            "Operation completed in standalone mode; call the next development tool to continue.",
        );
    }
    if let (Some(id), Some(object)) = (operation_id, output.as_object_mut()) {
        object.insert("operation_id".into(), Value::String(id.to_string()));
        if name != "apply_patch" {
            if let Some(change_id) = object
                .get("change_id")
                .and_then(Value::as_str)
                .map(str::to_string)
            {
                let _ = crate::review::attach_operation(ctx.workspace.root(), &change_id, id);
            }
        }
    }
    if output.get("ok").and_then(Value::as_bool) == Some(false) {
        *output = attach_harness_status(ctx, std::mem::take(output), true);
        *output = attach_recovery_guidance(std::mem::take(output));
    }
}

fn finish_operation_tracking(
    ctx: &ToolContext,
    name: &str,
    args: &Value,
    operation_id: Option<&str>,
    output: &Value,
) {
    let Some(operation_id) = operation_id else {
        return;
    };
    let succeeded = output.get("ok").and_then(Value::as_bool) == Some(true);
    let _ = ctx.harness.record_operation(OperationRecordInput {
        operation_id: Some(operation_id.to_string()),
        tool: name.to_string(),
        kind: if succeeded { "completed" } else { "failed" }.into(),
        input_summary: operation_input(args),
        result_summary: json!({
            "ok": succeeded,
            "tool": name,
            "affected_files": output.get("affected_files")
        }),
    });
}

fn standalone_operation(name: &str) -> bool {
    matches!(name, "patch_check" | "apply_patch" | "exec_command")
}

fn should_log_operation(name: &str) -> bool {
    standalone_operation(name)
        || matches!(
            name,
            "git_status" | "git_diff" | "git_log" | "git_show" | "git_blame"
        )
}

fn operation_input(args: &Value) -> Value {
    json!({
        "arguments_present": !args.is_null(),
        "reason": args.get("reason")
    })
}
