mod common;

use std::path::{Path, PathBuf};

use coding_tools_mcp_desktop_lib::tools::{call_tool, ToolContext};
use serde_json::{json, Value};

#[cfg(windows)]
const TEST_PYTHON: &str = "python";
#[cfg(not(windows))]
const TEST_PYTHON: &str = "python3";

struct WorkspaceFixture {
    root: PathBuf,
    harness: PathBuf,
    _temp: tempfile::TempDir,
}

#[test]
fn running_command_is_shared_across_tool_contexts_for_the_same_workspace() {
    let fixture = fixture_root("fresh");
    let first = ctx(&fixture);
    let second = ToolContext::for_test(
        fixture.root.clone(),
        fixture._temp.path().join("second-harness"),
    )
    .expect("second tool context");

    let started = call_tool(
        &first,
        "exec_command",
        &json!({
            "cmd": format!("{TEST_PYTHON} -c \"import time; print('WORKSPACE_COMMAND_READY', flush=True); time.sleep(5)\""),
            "timeout_ms": 10_000,
            "yield_time_ms": 0
        }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let command_id = started["command_id"].as_str().expect("command id");
    assert_eq!(started["session_id"], command_id);
    assert_eq!(started["command_state"], "running");
    assert!(started["created_at"].as_str().is_some());
    assert!(started["started_at"].as_str().is_some());
    assert_eq!(started["finished_at"], Value::Null);
    let stdout_ref = started["output_refs"]["stdout"]
        .as_str()
        .expect("stdout ref");
    assert!(stdout_ref.starts_with("command:"));

    std::thread::sleep(std::time::Duration::from_millis(100));
    let output = call_tool(
        &second,
        "read_output",
        &json!({"output_ref": stdout_ref, "limit": 4096}),
    );
    assert_eq!(output["ok"], true, "{output}");
    assert_eq!(output["command_id"], command_id);
    assert!(output["content"]
        .as_str()
        .unwrap_or_default()
        .contains("WORKSPACE_COMMAND_READY"));

    let killed = call_tool(
        &second,
        "kill_session",
        &json!({"command_id": command_id, "wait_ms": 2_000}),
    );
    assert_eq!(killed["ok"], true, "{killed}");
    assert_eq!(killed["command_id"], command_id);
    assert_eq!(killed["killed"], true);
    assert_eq!(killed["command_state"], "killed");
    assert!(killed["finished_at"].as_str().is_some());

    let evicted = call_tool(
        &first,
        "read_output",
        &json!({"output_ref": stdout_ref, "limit": 4096}),
    );
    assert_eq!(evicted["ok"], false);
    assert_eq!(evicted["error"]["code"], "COMMAND_EVICTED");
    assert_eq!(evicted["error"]["details"]["command_state"], "evicted");
    assert_eq!(evicted["error"]["recovery"]["action"], "start_new_command");
}

#[test]
fn command_reconciles_natural_process_exit_across_contexts() {
    let fixture = fixture_root("fresh");
    let first = ctx(&fixture);
    let second = ToolContext::for_test(
        fixture.root.clone(),
        fixture._temp.path().join("reconcile-harness"),
    )
    .expect("second tool context");

    let started = call_tool(
        &first,
        "exec_command",
        &json!({
            "cmd": format!("{TEST_PYTHON} -c \"import time; print('DONE', flush=True); time.sleep(0.1)\""),
            "timeout_ms": 10_000,
            "yield_time_ms": 0
        }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let command_id = started["command_id"].as_str().expect("command id");
    std::thread::sleep(std::time::Duration::from_millis(300));

    let reconciled = call_tool(
        &second,
        "write_stdin",
        &json!({"command_id": command_id, "chars": "", "yield_time_ms": 0}),
    );
    assert_eq!(reconciled["ok"], true, "{reconciled}");
    assert_eq!(reconciled["command_state"], "exited");
    assert_eq!(reconciled["status"], "exited");
    assert_eq!(reconciled["termination_reason"], "exited");
    assert!(reconciled["finished_at"].as_str().is_some());

    let cleanup = call_tool(
        &second,
        "kill_session",
        &json!({"command_id": command_id, "wait_ms": 0}),
    );
    assert_eq!(cleanup["ok"], true, "{cleanup}");
}

#[test]
fn large_command_output_keeps_head_and_tail_with_eviction_metadata() {
    let fixture = fixture_root("fresh");
    let first = ctx(&fixture);
    let second = ToolContext::for_test(
        fixture.root.clone(),
        fixture._temp.path().join("large-output-harness"),
    )
    .expect("second tool context");
    let payload_bytes = 10_000_000usize;

    let started = call_tool(
        &first,
        "exec_command",
        &json!({
            "cmd": format!(
                "{TEST_PYTHON} -c \"import sys,time; sys.stdout.write('UNIQUE_HEAD_ERROR\\n' + 'x'*{payload_bytes} + '\\nUNIQUE_TAIL_ERROR\\n'); sys.stdout.flush(); time.sleep(5)\""
            ),
            "timeout_ms": 15_000,
            "yield_time_ms": 0,
            "max_output_bytes": 65_536
        }),
    );
    assert_eq!(started["ok"], true, "{started}");
    let command_id = started["command_id"].as_str().expect("command id");
    let stdout_ref = started["output_refs"]["stdout"]
        .as_str()
        .expect("stdout ref")
        .to_string();

    let mut snapshot = Value::Null;
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        snapshot = call_tool(
            &second,
            "write_stdin",
            &json!({"command_id": command_id, "chars": "", "yield_time_ms": 0, "max_output_bytes": 65_536}),
        );
        if snapshot["stdout_retention"]["total_bytes"]
            .as_u64()
            .unwrap_or(0)
            >= payload_bytes as u64
        {
            break;
        }
    }
    assert_eq!(snapshot["ok"], true, "{snapshot}");
    assert!(
        snapshot["stdout_retention"]["total_bytes"]
            .as_u64()
            .unwrap_or(0)
            >= payload_bytes as u64
    );
    assert!(
        snapshot["stdout_retention"]["evicted_bytes"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
    let preview = snapshot["stdout"].as_str().unwrap_or_default();
    assert!(preview.contains("UNIQUE_HEAD_ERROR"));
    assert!(preview.contains("UNIQUE_TAIL_ERROR"));

    let head = call_tool(
        &second,
        "read_output",
        &json!({"output_ref": stdout_ref, "offset": 0, "limit": 131_072}),
    );
    assert_eq!(head["ok"], true, "{head}");
    assert!(head["content"]
        .as_str()
        .unwrap_or_default()
        .contains("UNIQUE_HEAD_ERROR"));
    assert!(head["evicted_bytes"].as_u64().unwrap_or(0) > 0);
    let tail_offset = head["next_offset"].as_u64().expect("tail offset");
    assert!(tail_offset > head["head_retained_bytes"].as_u64().unwrap_or(0));

    let tail = call_tool(
        &first,
        "read_output",
        &json!({"output_ref": stdout_ref, "offset": tail_offset, "limit": 1_048_576}),
    );
    assert_eq!(tail["ok"], true, "{tail}");
    assert!(tail["content"]
        .as_str()
        .unwrap_or_default()
        .contains("UNIQUE_TAIL_ERROR"));
    assert_eq!(tail["next_offset"], Value::Null);

    let killed = call_tool(
        &second,
        "kill_session",
        &json!({"command_id": command_id, "wait_ms": 2_000}),
    );
    assert_eq!(killed["ok"], true, "{killed}");
}

fn fixture_root(name: &str) -> WorkspaceFixture {
    let temp = tempfile::tempdir().expect("temp workspace");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/workspaces")
        .join(name);
    assert!(
        source.is_dir(),
        "missing workspace fixture: {}",
        source.display()
    );
    let root = temp.path().join("workspace");
    common::copy_dir_all(&source, &root).expect("copy workspace fixture");
    let harness = temp.path().join("harness");
    WorkspaceFixture {
        root,
        harness,
        _temp: temp,
    }
}

fn ctx(fixture: &WorkspaceFixture) -> ToolContext {
    ToolContext::for_test(fixture.root.clone(), fixture.harness.clone()).expect("tool context")
}
