use serde_json::{json, Value};

use crate::tools::context::ToolContext;

pub(super) fn attach_recovery_guidance(mut output: Value) -> Value {
    let Some(error) = output.get("error") else {
        return output;
    };
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let code = error
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or_default();

    if code == "INVALID_ARGUMENT" && message.starts_with("Unknown tool:") {
        if let Some(object) = output.as_object_mut() {
            object.insert(
                "recovery".into(),
                json!({
                    "type": "capability_discovery_mismatch",
                    "automatic_action": "refresh_tool_discovery",
                    "retry_recommended": true,
                    "user_message": "MCP capability is temporarily out of sync. Refreshing available tools is recommended before retrying."
                }),
            );
        }
    }

    output
}

pub(super) fn attach_harness_status(
    ctx: &ToolContext,
    mut output: Value,
    standalone: bool,
) -> Value {
    let mut status = ctx.harness.status();
    if standalone {
        status.next_actions.clear();
    }
    status.next_actions = filter_exposed_actions(ctx, status.next_actions);
    if let Some(object) = output.as_object_mut() {
        object.insert(
            "harness".into(),
            serde_json::to_value(status).unwrap_or_else(|_| {
                json!({
                    "status": "unavailable",
                    "reason": "Unable to serialize harness state"
                })
            }),
        );
        if standalone {
            attach_standalone_metadata(
                &mut output,
                "Command did not succeed; check stderr and exit_code or adjust arguments and retry.",
            );
        }
    }
    output
}

pub(super) fn attach_standalone_metadata(output: &mut Value, recovery_hint: &str) {
    if let Some(object) = output.as_object_mut() {
        object.insert("harness_mode".into(), Value::String("standalone".into()));
        object.insert("next_actions".into(), json!([]));
        object.insert(
            "recovery_hint".into(),
            Value::String(recovery_hint.to_string()),
        );
    }
}

fn filter_exposed_actions(ctx: &ToolContext, actions: Vec<String>) -> Vec<String> {
    let exposed = crate::tools::registry::exposed_tool_names_cached(ctx.tool_profile);
    actions
        .into_iter()
        .filter(|action| exposed.contains(&action.as_str()))
        .collect()
}
