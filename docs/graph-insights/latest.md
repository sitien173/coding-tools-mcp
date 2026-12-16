# Project Graph Insights

Updated: 2026-11-24. Completed 5 rounds of Clean Code and engineering optimization across the project (Wave 1-5), retaining the MCP-only, LAN federation, and Upstream MCP aggregation/takeover architecture, with frontend and script workflows unified on `pnpm`.

## Index & Coverage

Local index refreshed via GitNexus CLI (schema 4): 9,734 nodes, 26,424 edges, 431 clusters, 668 execution flows. Full-workspace `detect-changes --scope all` covers 312 files, 584 symbols, and 373 affected flows (overall risk `critical`, no `partial` / `truncated` flags). Cross-language Tauri IPC contracts are verified 1:1 automatically by `tests/ipc-contract.test.mjs`, closing blind spots where the graph cannot trace cross-language calls.

## Primary Execution Path

Vue routes / pages -> `ui-model` / `workspace-status-cache` / domain composables (`use-gateway-settings`, `use-lan-peers`, `use-upstream-mcp` + `upstream-draft`) -> `api` Tauri invoke -> Rust `commands` / `AppState` -> `DataStore` / `RuntimeSupervisor` -> MCP Gateway (`listener` / `gateway_handlers` / `upstream_mcp::manager` / `lan_peer`) and unified tool execution core.

Shared foundational utilities are consolidated in: `util/{fs,http,json,text,time}`, `mcp/sse`, `tunnel/process`, `upstream_mcp/rpc_mux`, `platform/process_common`, `src/lib/{formatters,validators,events}`, `src/components/settings/KeyValueSecretEditor.vue`.

## Regression Evidence

- `pnpm run verify` all green: version consistency (`0.3.10`), UI component catalog sync (14 items), `vue-tsc --noEmit`, `biome lint --error-on-warnings` (0 errors / 0 warnings), `knip` (0 unused files/exports/deps), 70 frontend tests (including IPC contract and `formatters`/`validators` behavior tests), and Vite production build.
- Dual-target Rust verification all green: `cargo fmt --check`, zero warnings in `cargo clippy -- -D warnings` for both desktop and headless (`--no-default-features`) targets; 490 desktop tests (392 unit + 98 integration) and 484 headless tests (386 unit + 98 integration) passing.
