# How to Develop

> This document describes the development workflow for Coding Tools MCP. Prerequisites follow `AGENTS.md`, the MCP Probe Kit Skill, the active Planning Mode, and repository policies.

## Entry Points

Run the desktop app:

```bash
pnpm install --frozen-lockfile
pnpm run desktop
```

For frontend-only work you can run `pnpm run dev`, but it cannot verify Tauri IPC, tray behavior, runtime, or keyring integration, so feature acceptance should still run under `pnpm run desktop`.

## Planning Mode

Planning Mode is controlled by the desktop app:

- **Direct**: normal development tools run directly;
- **Plan**: workspace writes and command execution are blocked server-side; only analysis and planning are allowed;
- **Goal**: write operations require an active focused Goal; if a Plan is also focused, it must belong to that Goal and be executable.

Agents must not bypass mode gates via chat. Long-running work can create a Goal / Plan and request human review when finished.

## Recommended Workflow

```text
Inspect workspace / git status
-> Read relevant code and current project-context
-> Define Goal / Plan (when needed)
-> Make small, focused edits
-> Run targeted tests
-> Inspect diff
-> Run quality gates
-> Commit in logical batches
-> Request Goal / Plan review
```

A Harness Task is not required for ordinary code edits; use Harness Tasks for long-running work that needs extra baselines, event streams, or recovery.

## Tool API Rules

The default `compact` profile uses Stable Tool API v2. When adding Goal, Plan, Task, or History lifecycle actions, prefer adding an `action` to these aggregate entry points:

```text
history_manage
planning_manage
task_manage
```

Avoid adding unnecessary top-level tools. Legacy lifecycle tools remain only as a compatibility layer.

All MCP tool execution must go through:

```rust
tools::dispatch::call_tool
```

Transport layers must not duplicate policy checks, planning gates, or tool business logic.

## OAuth Rules

MCP OAuth lives in `auth/oauth_flow.rs`. When editing OAuth, preserve at minimum:

- PKCE accepts `S256` only;
- Dynamic clients may only use registered redirect URIs;
- Access tokens and refresh tokens are never interchangeable;
- Static client compatibility remains intact;
- Metadata matches actual endpoints and grants.

## Planning / Execution State Rules

Ownership boundaries:

- Planning stores Goals / Plans and human acceptance;
- Harness stores Tasks / operations / events;
- History stores long-term conversation records;
- Execution Ledger stores only the current execution projection linking all three.

Do not introduce a fourth duplicate "current task state."

## Versioning & Releases

Feature or bugfix releases that produce installers must bump versions together in:

1. `package.json`;
2. `package-lock.json` root version (if present);
3. `src-tauri/Cargo.toml`;
4. This package's version in `src-tauri/Cargo.lock`;
5. `src-tauri/tauri.conf.json`.

Code, test, or doc changes that do not ship a release bundle do not require an early version bump.

## Pre-Commit Quality Gate

Run the single unified entry point to cover all frontend, script, and Rust (desktop + Linux headless) checks:

```bash
pnpm run verify
```

Optionally enable the repository's native Git `pre-push` hook:

```bash
git config core.hooksPath .githooks
```

Individual checks are also available: `pnpm run check:fe`, `pnpm run lint`, `pnpm run check:dead`, `pnpm run check:rust:fmt`, `pnpm run check:rust:clippy`, `pnpm run check:rust:test`.

If `rustfmt` or `clippy` is missing locally, do not silently skip it; note the environment limitation and ensure CI's stable toolchain installs those components.

---
*Back to index: [../project-context.md](../project-context.md)*

## UI Development

Shared visuals use semantic variables from `design-system.css`; page styles handle layout only. New shared components must have real consumers and update `docs/ui/component-catalog.json`. The dev route `/dev/ui` inspects themes, brand colors, controls, and keyboard states, and is not registered in production builds.

Do not create separate task-focus state or independent status polling in pages: use `ui-model.ts` and shared stores; settings saves read and merge their own fields through the module-level queue.
