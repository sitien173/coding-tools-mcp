use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityStatus {
    pub status: String,
    pub reason: String,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessStatus {
    pub schema_version: u32,
    pub workspace_id: String,
    pub writable: bool,
    pub reason: String,
    pub recoverable: bool,
    pub branch: Option<String>,
    pub head: Option<String>,
    pub capabilities: HashMap<String, CapabilityStatus>,
    pub next_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChangeRecord {
    pub path: String,
    pub status: String,
    pub before_sha256: Option<String>,
    pub after_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationRecord {
    pub id: String,
    pub workspace_id: String,
    pub tool: String,
    pub kind: String,
    pub input_summary: Value,
    pub result_summary: Value,
    pub reason: Option<String>,
    #[serde(default)]
    pub affected_files: Vec<FileChangeRecord>,
    pub created_at: String,
}
