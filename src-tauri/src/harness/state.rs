use std::collections::HashMap;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::baseline::{git_branch_and_head, timestamp, workspace_id};
use super::model::{CapabilityStatus, HarnessStatus, OperationRecord, SCHEMA_VERSION};
use super::store::{HarnessError, HarnessResult, HarnessStore};

#[derive(Debug, Clone)]
pub struct Harness {
    workspace_root: PathBuf,
    workspace_id: String,
    store: HarnessStore,
}

#[derive(Debug, Clone)]
pub struct OperationRecordInput {
    pub operation_id: Option<String>,
    pub tool: String,
    pub kind: String,
    pub input_summary: serde_json::Value,
    pub result_summary: serde_json::Value,
}

impl Harness {
    pub fn new(workspace_root: PathBuf, harness_root: PathBuf) -> HarnessResult<Self> {
        let workspace_root = workspace_root
            .canonicalize()
            .map_err(|e| HarnessError::new("WORKSPACE_UNAVAILABLE", e.to_string()))?;
        let workspace_id = workspace_id(&workspace_root);
        Ok(Self {
            workspace_root,
            workspace_id,
            store: HarnessStore::new(harness_root)?,
        })
    }

    /// Hot-path constructor when `workspace_root` is already canonicalized (e.g. from `Workspace`).
    /// Skips redundant `canonicalize` and defers `create_dir_all` until a write occurs.
    pub fn for_canonical_workspace(workspace_root: PathBuf, harness_root: PathBuf) -> Self {
        let workspace_id = workspace_id(&workspace_root);
        Self {
            workspace_root,
            workspace_id,
            store: HarnessStore::new_lazy(harness_root),
        }
    }

    pub fn default_root() -> HarnessResult<PathBuf> {
        let root = dirs::data_local_dir()
            .or_else(dirs::data_dir)
            .ok_or_else(|| {
                HarnessError::new(
                    "STORE_UNAVAILABLE",
                    "Unable to determine application data directory",
                )
            })?;
        Ok(root.join("coding-tools-mcp").join("harness"))
    }

    pub fn workspace_id(&self) -> &str {
        &self.workspace_id
    }

    pub fn store_root(&self) -> &Path {
        self.store.root()
    }

    pub fn record_operation(&self, input: OperationRecordInput) -> HarnessResult<OperationRecord> {
        let reason = input
            .input_summary
            .get("reason")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);
        let operation = OperationRecord {
            id: input
                .operation_id
                .unwrap_or_else(|| Uuid::new_v4().simple().to_string()),
            workspace_id: self.workspace_id.clone(),
            tool: input.tool,
            kind: input.kind,
            input_summary: input.input_summary,
            result_summary: input.result_summary,
            reason,
            affected_files: Vec::new(),
            created_at: timestamp(),
        };
        self.store
            .append_operation(&self.workspace_id, &operation)?;
        Ok(operation)
    }

    pub fn list_operations(
        &self,
        offset: usize,
        limit: usize,
    ) -> HarnessResult<Vec<OperationRecord>> {
        self.store
            .list_operations(&self.workspace_id, offset, limit)
    }

    pub fn status(&self) -> HarnessStatus {
        let (branch, head) = git_branch_and_head(&self.workspace_root);

        let mut capabilities = HashMap::new();
        capabilities.insert(
            "read".into(),
            CapabilityStatus {
                status: "available".into(),
                reason: "Workspace read access is available".into(),
                recoverable: true,
            },
        );
        capabilities.insert(
            "write".into(),
            CapabilityStatus {
                status: "available".into(),
                reason: "Direct workspace modification is allowed".into(),
                recoverable: true,
            },
        );
        capabilities.insert(
            "exec".into(),
            CapabilityStatus {
                status: "available".into(),
                reason: "Direct command execution is allowed".into(),
                recoverable: true,
            },
        );
        capabilities.insert(
            "git".into(),
            CapabilityStatus {
                status: if branch.is_some() && head.is_some() {
                    "available"
                } else {
                    "degraded"
                }
                .into(),
                reason: if branch.is_some() && head.is_some() {
                    "Current branch and HEAD read"
                } else {
                    "Current workspace is not a readable Git repository"
                }
                .into(),
                recoverable: true,
            },
        );
        capabilities.insert(
            "network".into(),
            CapabilityStatus {
                status: "managed_by_policy".into(),
                reason: "Network access is controlled by tool policy".into(),
                recoverable: true,
            },
        );

        HarnessStatus {
            schema_version: SCHEMA_VERSION,
            workspace_id: self.workspace_id.clone(),
            writable: true,
            reason: "Workspace allows direct read, write, and execution".into(),
            recoverable: true,
            branch,
            head,
            capabilities,
            next_actions: vec!["read_file".into(), "git_status".into()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn status_keeps_read_and_write_available() {
        let workspace = tempdir().expect("workspace");
        let harness_root = tempdir().expect("harness");
        fs::write(workspace.path().join("main.rs"), "fn main() {}\n").expect("file");
        let harness = Harness::new(
            workspace.path().to_path_buf(),
            harness_root.path().to_path_buf(),
        )
        .expect("harness");

        let status = harness.status();
        assert!(status.writable);
        assert_eq!(status.capabilities["read"].status, "available");
        assert_eq!(status.capabilities["write"].status, "available");
        assert!(!status.next_actions.contains(&"start_task".to_string()));
    }
}
