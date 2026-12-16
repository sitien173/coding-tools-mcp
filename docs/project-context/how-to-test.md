# How to Test

> This document describes the tests and quality gates that currently exist in the repository.

## Test Layers

| Layer | Command / Framework | Location |
| --- | --- | --- |
| Rust unit tests | `cargo test` | `#[cfg(test)]` in `src-tauri/src/**` |
| Rust integration tests | `cargo test` | `src-tauri/tests/` |
| MCP Tool Contract | `cargo test --test call_tool_contract` | `src-tauri/tests/call_tool_contract.rs` |
| Security Contract | `cargo test --test call_tool_security` | `src-tauri/tests/call_tool_security.rs` |
| Harness | `cargo test --test harness_state --test harness_tool_contract` | `src-tauri/tests/` |
| History Session | `cargo test --test history_session` | `src-tauri/tests/history_session.rs` |
| Frontend type/component check | `npm run check` | Vue 3 / `vue-tsc` / TypeScript |
| Frontend state/concurrency/route regression | `npm run test:ui`, Node test runner | `tests/*.test.mjs` |
| Frontend production build | `npm run build` | Vite 6 |

This repository does not configure Vitest. The legacy Python compliance suite is no longer in the active code path; minimal fixtures required by Rust contract/security tests live in `src-tauri/tests/fixtures/compliance/`.

## Daily Verification

Run targeted tests first for small edits:

```bash
cd src-tauri
cargo test auth::
cargo test planning::
cargo test tools::
```

Run the full quality gate before committing:

```bash
npm run check
npm run build

cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets --locked
```

## Core Regression Requirements

### Tool API / Dispatch

- The `compact` profile prefers Stable Tool API v2 aggregate entry points;
- Legacy profiles preserve legacy tools;
- MCP calls must route through unified `call_tool`;
- Plan / Goal permission gates must distinguish read vs. write based on the aggregate tool's `action`.

### OAuth

- Authorization Code + PKCE S256;
- Dynamic Client Registration;
- Exact redirect URI enforcement;
- Refresh tokens can exchange for a new token pair;
- Refresh JWTs cannot be used as MCP access tokens;
- Static client compatibility tests continue to pass.

### Execution Ledger

- Focused Goal / Plan / Step project accurately;
- Harness Task IDs link correctly;
- History checkpoint paths link correctly;
- Failed write operations record the last error;
- Legacy `Goal.execution_checkpoint` stays synchronized with the ledger.

### Security

Integration tests must continuously cover:

- Workspace path traversal;
- Shell chaining / command policy;
- Protected repository assets;
- Dangerous operation confirmation;
- Write gates in Goal / Plan modes.

## CI

`.github/workflows/ci.yml` runs on manual trigger (`workflow_dispatch`), installing `rustfmt` and `clippy`, then running Rust fmt, Clippy `-D warnings`, locked build/test, and frontend check/build.

The legacy Python compliance suite may still serve as migration reference, but does not replace current Rust tests.

---
*Back to index: [../project-context.md](../project-context.md)*

## UI Regression Suite

`pnpm run verify` (aliased as `pnpm run test:release`) runs version consistency, component catalog sync check, `vue-tsc`, Biome lint, `knip` dead-code check, frontend regression and IPC contract tests, production build, and Rust desktop + Linux headless `fmt` / `clippy -D warnings` / `cargo test --locked`. Frontend tests cover status mapping, progress, unknown health, legacy routes, cache invalidation races, settings queues, draft lifecycle, and 1:1 frontend/backend IPC contracts.

After `pnpm run dev`, visiting `/tests/fixtures/ui.html#/` opens an isolated test harness whose IPC reads and writes in-memory mock data (excluded from production builds). Controls can simulate empty workspaces, save failures, acceptance failures, and post-success refresh failures. Mock-data verification must not replace testing real Tauri IPC, windows, and platform interactions.
