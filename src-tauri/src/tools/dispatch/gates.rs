use serde_json::{json, Value};

use crate::tools::policy::PolicyError;
use crate::tools::workspace::{tool_err, WorkspaceError};

pub(super) fn policy_tool_err(err: PolicyError) -> Value {
    let (code, message, reason, suggestion) = match err {
        PolicyError::ProtectedRepositoryAsset(message) => (
            "PROTECTED_REPOSITORY_ASSET",
            message,
            "policy_rejected",
            "根据错误信息修正参数后重试",
        ),
        PolicyError::TemporaryAuthorizationRequired(message) => (
            "HIGH_RISK_TEMPORARY_AUTHORIZATION_REQUIRED",
            message,
            "local_temporary_authorization_required",
            "由目标设备所有者在本机设置中开启临时授权，AI 不能自行授权",
        ),
        PolicyError::ConfirmationRequired(message) => (
            "DANGEROUS_OPERATION_REQUIRES_CONFIRMATION",
            message,
            "confirmation_required",
            "为危险操作补充 confirm=true，确认后再重试",
        ),
        PolicyError::CommandNotAllowlisted(message) => (
            "POLICY_REJECTED",
            message,
            "command_not_allowlisted",
            "检查当前生效的权限模式及其继承来源；仅在受限模式下需要调整命令白名单",
        ),
        PolicyError::WorkspacePathRestricted(message) => (
            "POLICY_REJECTED",
            message,
            "workspace_path_restricted",
            "检查工作目录及文件系统访问范围；增加命令白名单不能解除路径限制",
        ),
        PolicyError::ShellSyntaxRejected(message) => (
            "POLICY_REJECTED",
            message,
            "shell_syntax_rejected",
            "移除未加引号的 shell 操作符；引号内的程序参数可以保留",
        ),
        PolicyError::Rejected(message) => (
            "POLICY_REJECTED",
            message,
            "policy_rejected",
            "根据错误信息修正参数后重试",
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
