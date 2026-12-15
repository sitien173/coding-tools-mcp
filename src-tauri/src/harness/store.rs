use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use crate::util::fs::{lock_file as acquire_file_lock, FileLock};

use super::model::OperationRecord;

const STORE_LOCK_FILE: &str = ".store.lock";

#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct HarnessError {
    code: &'static str,
    message: String,
}

impl HarnessError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn code(&self) -> &'static str {
        self.code
    }
}

pub type HarnessResult<T> = Result<T, HarnessError>;

#[derive(Debug, Clone)]
pub struct HarnessStore {
    root: PathBuf,
}

impl HarnessStore {
    pub fn new(root: PathBuf) -> HarnessResult<Self> {
        fs::create_dir_all(&root)
            .map_err(|e| HarnessError::new("STORE_UNAVAILABLE", e.to_string()))?;
        Ok(Self { root })
    }

    /// Construct a store without creating directories upfront; write operations
    /// lazily ensure parent directories before acquiring locks or writing files.
    pub fn new_lazy(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn workspace_dir(&self, workspace_id: &str) -> PathBuf {
        self.root.join("workspaces").join(workspace_id)
    }

    fn workspace_lock_path(&self, workspace_id: &str) -> PathBuf {
        self.workspace_dir(workspace_id).join(STORE_LOCK_FILE)
    }

    fn lock_workspace(&self, workspace_id: &str) -> HarnessResult<FileLock> {
        acquire_file_lock(&self.workspace_lock_path(workspace_id)).map_err(io_error)
    }

    fn operations_path(&self, workspace_id: &str) -> PathBuf {
        self.workspace_dir(workspace_id).join("operations.jsonl")
    }

    pub fn append_operation(
        &self,
        workspace_id: &str,
        operation: &OperationRecord,
    ) -> HarnessResult<()> {
        let _lock = self.lock_workspace(workspace_id)?;
        append_jsonl_unlocked(&self.operations_path(workspace_id), operation)
    }

    pub fn list_operations(
        &self,
        workspace_id: &str,
        offset: usize,
        limit: usize,
    ) -> HarnessResult<Vec<OperationRecord>> {
        let path = self.operations_path(workspace_id);
        if !path.exists() {
            return Ok(Vec::new());
        }
        let file = File::open(path).map_err(io_error)?;
        let mut operations = Vec::new();
        for line in BufReader::new(file).lines().skip(offset).take(limit.max(1)) {
            let line = line.map_err(io_error)?;
            match serde_json::from_str(&line) {
                Ok(operation) => operations.push(operation),
                Err(_) => break,
            }
        }
        Ok(operations)
    }
}

fn io_error(error: std::io::Error) -> HarnessError {
    HarnessError::new("STORE_IO_FAILED", error.to_string())
}

fn append_jsonl_unlocked<T: serde::Serialize>(path: &Path, value: &T) -> HarnessResult<()> {
    let mut payload = serde_json::to_vec(value)
        .map_err(|e| HarnessError::new("STORE_SERIALIZE_FAILED", e.to_string()))?;
    payload.push(b'\n');
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_error)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(io_error)?;
    file.write_all(&payload).map_err(io_error)
}
