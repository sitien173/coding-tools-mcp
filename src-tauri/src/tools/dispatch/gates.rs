use serde_json::{json, Value};

use crate::tools::policy::PolicyError;
use crate::tools::workspace::{tool_err, WorkspaceError};

pub(super) fn policy_tool_err(err: PolicyError) -> Value {
    let (code, message, reason, suggestion) = match err {
        PolicyError::ProtectedRepositoryAsset(message) => (
            "PROTECTED_REPOSITORY_ASSET",
            message,
            "policy_rejected",
            "Fix the arguments according to the error message and retry",
        ),
        PolicyError::TemporaryAuthorizationRequired(message) => (
            "HIGH_RISK_TEMPORARY_AUTHORIZATION_REQUIRED",
            message,
            "local_temporary_authorization_required",
            "Ask the target device owner to enable temporary authorization in local settings; AI cannot self-authorize",
        ),
        PolicyError::ConfirmationRequired(message) => (
            "DANGEROUS_OPERATION_REQUIRES_CONFIRMATION",
            message,
            "confirmation_required",
            "Add confirm=true for dangerous operations and retry after confirming",
        ),
        PolicyError::CommandNotAllowlisted(message) => (
            "POLICY_REJECTED",
            message,
            "command_not_allowlisted",
            "Check the active permission mode and its inheritance source; command allowlist adjustments are only needed in restricted mode",
        ),
        PolicyError::WorkspacePathRestricted(message) => (
            "POLICY_REJECTED",
            message,
            "workspace_path_restricted",
            "Check the working directory and filesystem scope; adding to the command allowlist does not lift path restrictions",
        ),
        PolicyError::ShellSyntaxRejected(message) => (
            "POLICY_REJECTED",
            message,
            "shell_syntax_rejected",
            "Remove unquoted shell operators; quoted program arguments may be kept",
        ),
        PolicyError::Rejected(message) => (
            "POLICY_REJECTED",
            message,
            "policy_rejected",
            "Fix the arguments according to the error message and retry",
        ),
    };
    tool_err(WorkspaceError::ToolDetails {
        code,
        message,
        category: "policy",
        retryable: false,
        details: json!({
            "stage": "policy",
            "reason": reason,
            "recoverable": reason != "confirmation_required",
            "suggestion": suggestion
        }),
    })
}
