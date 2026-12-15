use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::tools::git::run_git_bytes;

const BASELINE_GIT_TIMEOUT: Duration = Duration::from_secs(5);
const BASELINE_GIT_MAX_STDOUT_BYTES: usize = 64 * 1024;

pub(super) fn git_branch_and_head(root: &Path) -> (Option<String>, Option<String>) {
    let branch = git_value(root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    if branch.is_none() {
        return (None, None);
    }
    let head = git_value(root, &["rev-parse", "HEAD"]);
    (branch, head)
}

fn git_value(root: &Path, args: &[&str]) -> Option<String> {
    let output = run_git_bytes(
        root,
        args,
        BASELINE_GIT_TIMEOUT,
        BASELINE_GIT_MAX_STDOUT_BYTES,
    )
    .ok()?;
    if !output.success {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!value.is_empty()).then_some(value)
}

pub(super) fn workspace_id(root: &Path) -> String {
    let mut hasher = Sha256::new();
    hasher.update(root.to_string_lossy().as_bytes());
    format!("{:x}", hasher.finalize())[..32].to_string()
}

pub(super) fn timestamp() -> String {
    crate::util::time::unix_now_ms().to_string()
}
