---
name: goal
description: >-
  Drives Coding Tools MCP desktop development to completion against old/ parity.
  Use when the user invokes /goal, says start developing until done, or asks to finish the
  rust-desktop-client spec with shared MCP/Actions tool core aligned to old/.
disable-model-invocation: true
---

# /goal - Develop Until Done

Start developing until complete.

## Architecture Constraints

- **Shared tool core**: MCP and Actions must only call `tools::call_tool`; policy validation is unified inside `call_tool`.
- **Actions exposure layer**: `validate_actions_exposure` only checks whether a tool is on the OpenAPI allowlist; never duplicate exec/patch argument validation.
- **Legacy parity**: tool names, schemas, `ALLOWED_TOOLS`, and behavior follow `old/coding_tools_mcp/server.py` and `old/coding_tools_actions/policies.py`.
- **exec_command**: never default to passing the entire command into `bash`/`sh`; prefer direct **argv spawn** (`Command::new(exe).args(...)`) with an expanded allowlist (`pytest`/`python`/`cargo`/`npm`/`go`/`msbuild`/`dotnet`/`gradle`...) aligned to the legacy allowlist and covering Windows executable names.
- **Single file <500 lines**: use the `platform` trait; no PowerShell.
- **Dual ports**: MCP and Actions default to 28766 and are user-configurable; alert on port conflict.

## Definition of Done (per tasks.md)

**Priority: core logic > working end-to-end > tests (optional)**

1. **Phase 2 (Core)**: align `tools/` behavior with `old/`; share across MCP/Actions; complete P0 tool logic (direct exec, session, git suite, patch, file tools).
2. **Phase 3**: FRP + Cloudflare tunnel supervision; health check MVP; runtime integration.
3. **Phase 4**: tunnel/auth configuration UI (new layout).
4. **Acceptance**: `cargo build` + `npm run check` pass, ready for manual happy-path verification.

**Tests (low priority unless requested)**: do not port `old/tests/compliance/` proactively; add minimal unit tests only when fixing bugs. Use `cargo test` when available.

## Execution Flow

1. Read `docs/specs/rust-desktop-client/tasks.md` to find the next `[ ]` item.
2. Read the corresponding reference in `old/`, then edit Rust.
3. After each item: run `cargo build` (required); run tests only when there is regression risk or the user asks.
4. Do not stop while `cargo build` is red; log blockers in `docs/specs/rust-desktop-client/blockers.md` and continue with other items.
5. With multiple agents, split by directory: `tools/`, `mcp/`, `actions/`, `tunnel/`, `src/` UI; the lead agent merges integration conflicts.

## Reference Paths

| Topic | Legacy |
|------|------|
| Tool registry | `old/coding_tools_mcp/server.py` TOOL_REGISTRY |
| Actions allowlist | `old/coding_tools_actions/policies.py` |
| exec policy | `old/coding_tools_mcp/server.py` exec_command / _check_command_policy |
| Compliance tests | `old/tests/compliance/` |
