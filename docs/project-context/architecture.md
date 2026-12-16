# Architecture

> This document describes the current implementation architecture of Coding Tools MCP based strictly on verified codebase facts.

## Overview

Coding Tools MCP is a **local-first, cross-device AI development runtime decoupled from models and upstream agent harnesses**. The Tauri desktop app provides the control plane, while Linux Headless provides a GUI-free server deployment; both share the Rust Core, Global MCP gateway, workspace routing, and unified tool runtime.

![Cross-device execution architecture](../images/mcp-federation.svg)

Upstream harnesses (such as MCP-compatible Codex, Claude Code, Gemini, or custom clients) handle reasoning and tool selection; this project handles authorized tool execution, state persistence, verification, and auditing. See the [General Harness Connection Guide](../harness-connectors.md) for connection details.

```text
+----------------------------------------------+
| Vue 3 Desktop UI                             |
| Workspace / Dashboard / Planning / Settings  |
+----------------------+-----------------------+
                       | Tauri IPC
+----------------------v-----------------------+
| Rust Application Core                        |
| Workspace / Runtime / Auth / Planning        |
| History / Harness / Usage / Update           |
+----------------------------------------------+
| Unified Tool Runtime                         |
| file / patch / exec / git / skill / manage   |
+----------------------------------------------+
| MCP Streamable HTTP & Loopback Stdio Bridge  |
+----------------------+-----------------------+
                       |
      Local / Global Gateway / FRP / Cloudflare
```

## Directory Boundaries

| Path | Responsibility |
| --- | --- |
| `src-tauri/src/tools/` | Unified tool core, schemas, policy, file/Git/exec/history/planning/skill tools |
| `src-tauri/src/tools/dispatch.rs` | Single tool execution entry point (`call_tool`), wiring gates, policy, harness tracking, and snapshots |
| `src-tauri/src/tools/dispatch/` | `gates.rs` (Planning gates), `routing.rs` (tool routing), `cwd.rs` (default cwd rewrite & self-check), `ledger.rs` (Execution Ledger & context decoration) |
| `src-tauri/src/mcp/` | MCP Streamable HTTP transport, session state, and headless bridge |
| `src-tauri/src/mcp/stdio_bridge.rs` | `mcp-stdio` subcommand facade for desktop MCP hosts connecting to loopback `/mcp` over stdio |
| `src-tauri/src/mcp/stdio_bridge/` | `auth.rs` (loopback validation & private auth file), `compact.rs` (schema compaction & error adaptation), `transport.rs` (stdio framing & HTTP/SSE forwarding) |
| `src-tauri/src/mcp/server.rs` | Global MCP entry re-exports, protocol negotiation, and legacy single-workspace compatibility |
| `src-tauri/src/mcp/server/` | `scope.rs` (`workspace_id` resolution/validation), `dispatch.rs` (Global MCP dispatch & review linking) |
| `src-tauri/src/mcp/listener.rs` | HTTP listener, MCP RPC pipeline, session lifecycle, and shared OAuth URL resolution |
| `src-tauri/src/mcp/listener/` | `oauth_http.rs` (OAuth/DCR endpoints), `review_http.rs` & `review_page.html` (read-only review page, API, and cross-device `/review/peer/{device_id}/{id}` proxy) |
| `src-tauri/src/lan_peer.rs` | Cross-platform (macOS / Windows / Linux) LAN and overlay-network (EasyTier / Tailscale) peer discovery, 6-digit one-time PIN mutual pairing, and single-hop federation facade |
| `src-tauri/src/lan_peer/` | `crypto.rs` (HMAC-SHA256 & replay guard), `identity.rs` (device identity & `{device_id}:{workspace_id}` namespace), `discovery.rs` (UDP multicast/broadcast, virtual NIC unicast scan, concurrent HTTP cross-subnet probing), `pairing.rs` (mutual PIN handshake), `client.rs` & `server.rs` (multi-address failover, signed peer RPC, public tunnel isolation) |
| `src-tauri/src/upstream_mcp.rs` | Upstream MCP Hub facade aggregating external Stdio / Streamable HTTP / Legacy SSE MCP servers under the single Global MCP endpoint |
| `src-tauri/src/upstream_mcp/` | `model.rs` (config, secret separation, self-loop guard, on-disk tool cache), `naming.rs` (64-char collision-free naming), `transport_stdio.rs` / `transport_http.rs` / `transport_sse.rs` (three transports), `client.rs` (handshake & pagination), `manager.rs` (isolated per-server connection pool, lazy loading, idle reaping), `proxy_tools.rs` (`mcp_upstream_list` / `mcp_upstream_tools` / `mcp_upstream_call` meta-tools), `import.rs` (client scanner & `mcpServers` JSON import), `takeover.rs` (lossless JSON/TOML rewrite, automatic backup, one-click restore) |
| `src-tauri/src/computer.rs` | macOS Computer Use authorization control plane, lease state machine, and MCP orchestration |
| `src-tauri/src/computer/` | `geometry.rs` (Retina coordinate mapping), `action_policy.rs` (argument validation & sensitive action detection), `schema.rs` (MCP tool definitions), `native.rs` (native macOS FFI) |
| `src-tauri/src/review.rs` | Workspace / session / operation-level change snapshot facade |
| `src-tauri/src/review/` | `diff.rs` (directory pruning, redaction, unified diff), `git_scan.rs` (first-level Git repo & change scan), `store.rs` (JSON storage & multi-token issuance) |
| `src-tauri/src/tool_audit.rs` | Privacy-safe audit facade for authenticated MCP tool calls |
| `src-tauri/src/tool_audit/` | `sanitize.rs` (outcome classification & identifier redaction), `store.rs` (daily & workspace-partitioned JSONL storage with retention cleanup) |
| `src-tauri/src/platform/` | Cross-platform OS primitives, hidden background commands (`command.rs`), and single-instance coordination (`single_instance.rs`) |
| `src-tauri/src/auth/` | Bearer, OAuth Authorization Code, PKCE S256, DCR, Refresh Tokens |
| `src-tauri/src/planning/` | Direct / Plan / Goal modes, Goal/Plan lifecycle, Execution Ledger |
| `src-tauri/src/harness/` | Durable tasks, operation/event logs, baselines, and recovery info |
| `src-tauri/src/runtime/` | MCP lifecycle and process supervision |
| `src-tauri/src/tunnel/` | FRP / Cloudflare download, configuration, and process supervision |
| `src-tauri/src/global_gateway.rs` | Public tunnel for the single Global MCP endpoint |
| `src-tauri/src/workspace/` | Workspace configuration, persistence, and compatibility migrations |
| `src/` | Vue 3 desktop UI, Vue Router, Tauri API wrappers, and status presentation |
| `docs/history-session/` | In-project, auditable, lossless Markdown session archives |
| `.coding-tools/planning/state.json` | Project-local Goal / Plan / Execution Ledger state |

## Frontend State & UI Boundaries

Dashboard, sidebar, and workspaces share the presentation model in `ui-model.ts`: plan-first ordering, goals as linked context, separate completed vs. skipped steps, and verification records distinct from passing verification. App version and repository URL constants live in `app-meta.ts`. Six workspace tabs and six settings categories are mounted on hash routes; legacy settings paths redirect to the matching category and section.

The dashboard defaults to Projects, and `onboarding.ts` manages first-run skip and user-confirmed verification state (never treating service startup or config writes as client verification). `global-search.ts` maintains the full navigation index while showing common entries by default; collapsed advanced settings remain reachable via search and deep links. `LocalClientSetup.vue` detects and previews existing client configs over desktop IPC, and Rust validates config revision, conflicts, and format before appending changes and backing up the original file. Aggregation takeover remains separate from additive setup.

`async-resource.ts` manages per-request deduplication, staleness, and generation invalidation; `workspace-status-cache.ts` holds shared caches per workspace and resource type, refreshing on demand. Late responses only update their own still-valid generation. Rust DTOs, persistence, and IPC keep their authoritative ownership; frontend caches are discardable view projections.

`queued-writes.ts` holds the module-level settings write queue; each save unit re-reads current settings and merges only its own fields so unmounts or parallel category saves never clobber each other. `unsaved-changes.ts` registers active page drafts and prompts Save / Discard / Cancel on route leave or app close, preserving input on failure.

`src/styles/design-system.css` is the source of truth for semantic tokens and shared visual rules; page styles handle layout only. The component gallery route is registered in development builds only.

Complex views follow a "composable holds state + pure presentational children communicate via typed props/emits" boundary:

- **Tool Call Audit (`ToolAuditView.vue`)**: `src/lib/audit/use-tool-audit.ts` manages filtering, pagination, retention, and cleanup, composing `AuditFilterBar.vue`, `AuditRecordRow.vue`, and `AuditOverviewAndRetention.vue`; children never call APIs directly.
- **Computer Use Settings (`ComputerSettingsView.vue`)**: `src/lib/computer/use-computer-settings.ts` manages local authorization, polling, TCC troubleshooting hints, and approvals, composing `ComputerDiagnosticsBanner.vue` and `ComputerAuditPanel.vue`.
- **MCP Gateway Settings (`GatewaySettingsView.vue`)**: manages gateway config drafts and start/stop, composing `GeminiAppConnector.vue`, `GatewayTunnelConfigCard.vue`, and `GatewayHealthCard.vue`.
- **MCP Aggregation Hub (`UpstreamMcpSettingsView.vue`)**: `src/lib/upstream-mcp/use-upstream-mcp.ts` manages upstream configs, connectivity sync, multi-client scan/JSON import, and per-tool filtering, composing `UpstreamServerListCard.vue`, `UpstreamServerEditorModal.vue`, `UpstreamImportModal.vue`, and `UpstreamToolsModal.vue`.

Workspace Tauri commands preserve existing names and parameters; `src-tauri/src/commands/workspace.rs` re-exports implementations from `workspace/crud.rs`, `workspace/git.rs`, `workspace/ide.rs`, `workspace/reviews.rs`, and `workspace/terminal.rs`. The native terminal launcher is desktop-IPC only and opens a local terminal for the workspace ID without expanding MCP execution scope.

`review::snapshot_text_files` prunes excluded and sensitive directories (`node_modules`, `target`, `build`, etc.) during traversal while still capturing before/after snapshots for allowed commands so untracked, added, modified, and deleted source files are never missed based on command-name assumptions.

## Tool Runtime

Every MCP tool call must enter:

```text
tools::dispatch::call_tool
```

It centrally handles:

- Workspace path boundaries and command policy;
- Goal / Plan mode write gates;
- Harness operation / task recording;
- Tool dispatch and unified error structure;
- Execution Ledger updates (`dispatch/ledger.rs`);
- Planning context and recovery hints.

### Stable Tool API v2

The default `compact` profile exposes stable aggregate entry points:

```text
history_manage
planning_manage
task_manage
```

Lifecycle operations route via `action` so adding a new state operation does not churn the top-level MCP tool schema. Legacy tools (`history_session_*`, `create_goal`, `update_plan`, `start_task`, etc.) remain available in compatibility profiles.

`server_info.tool_api` and `capability_health_check.capability.tool_api` report the active Tool API version.

## Planning, Task, and History

Responsibilities are strictly separated:

- **Planning**: user goals, constraints, plans, and human acceptance;
- **Harness Task**: resumable execution tasks, operation events, and workspace baselines;
- **History**: long-term lossless archive of conversations and engineering facts.

The unified **Execution Ledger** sits at the top of Planning State and projects:

```text
Goal / Plan / Step
Task
last tool / last error
changed files
history checkpoint ref
verification
```

Legacy `Goal.execution_checkpoint` stays synchronized for compatibility.

## OAuth

MCP uses a unified OAuth runtime:

- Authorization Code;
- PKCE `S256`;
- Dynamic Client Registration (`/register`);
- `authorization_code` and `refresh_token` grants;
- Strict separation between Access and Refresh JWTs;
- Dynamic clients bound to registered redirect URIs.

Static Client ID / Secret remain supported for legacy clients.

## Runtime & Networking

The app runs a single Global MCP listener serving `/mcp` (plus desktop `coding-tools-mcp mcp-stdio` bridging to loopback `/mcp`). `workspace_list` returns registered workspaces; normal tool schemas accept an optional `workspace_id`, which clients should pass explicitly on every project-scoped call so routing stays stable even when a host drops transport sessions. Clients with persistent MCP sessions can still call `workspace_select` to bind an active workspace and omit `workspace_id` thereafter. When only one workspace exists, safe auto-selection is allowed. Either way, every request freezes an immutable `WorkspaceRequestContext` before execution so files, commands, Planning, History, output caches, and policies remain isolated by workspace root and never cross-talk through the desktop UI's active selection. FRP and Cloudflare Tunnel expose this single endpoint under Rust supervision with no Python runtime required.

### Multi-Device Federation & Execution Semantics

- Discover or explicitly target peers over LAN or trusted overlay networks (e.g., EasyTier / Tailscale) and pair to share workspaces; cloud servers can also join as Linux Headless nodes.
- The gateway resolves local IDs or `{device_id}:{workspace_id}` and executes single-hop, signed peer RPCs; files and commands run on the target device without copying projects to the entry device.
- Multiple MCP clients can share one gateway with isolated sessions and request contexts. Session isolation is not concurrent-write locking on the same repo, and the gateway does not perform automatic task scheduling or failover.
- **Global MCP Aggregation (Upstream MCP Hub)**: aggregates third-party Stdio / Streamable HTTP / Legacy SSE MCP servers under one Global MCP endpoint; each upstream supports direct prefixing (`{alias}__{tool}`) or lazy proxy (3 fixed `mcp_upstream_*` meta-tools for on-demand search and invocation), plus per-tool filtering, isolated secrets (`app_secrets`), self-loop blocking, idle subprocess reaping, and unified `ToolAudit` logging (`executionHost = upstream:...`).
- Local stdio, loopback HTTP, and public HTTPS all share the same gateway; built-in shell or file tools of an upstream harness are not automatically redirected to remote execution.
- Native Computer Use is macOS-only and requires explicit authorization; Linux Headless requires no GUI and does not expose macOS screen capabilities.

![Execution and history recovery](../images/mcp-workflow.svg)

## Security Boundaries

- Global default mode is `trusted`; new workspaces inherit the global command policy while existing custom permissions are preserved; host-wide AI terminal is not implemented.
- `port_tunnel/manager.rs` manages temporary mappings on the unified HTTPS gateway; `remote.rs` manages inbound leases for paired devices. Dynamic ports require explicit desktop owner approval, and the backend enforces targets, sensitive-port blocking, TTL, owner isolation, and a 5-mapping cap; closing or expiry frees slots, and revoked lease IDs are bounded against replay. See [Port Tunneling Guide](../port-tunnel.md).
- Inside a workspace, read/write/exec follow the active policy;
- Outside a workspace is read-only by default;
- Protected repository assets (`.git`, `.github`, etc.) have extra safeguards;
- Patches are preflight-checked and applied transactionally;
- High-risk commands require temporary authorization from the target device owner; MCP `confirm=true` cannot grant it, while other dangerous operations keep their own confirmation policies;
- MCP sessions are server-issued, and unknown or forged session IDs fail closed;
- `workspace_id` must reference a registered workspace ID (never a client-supplied root path) and is stripped before entering Tool Runtime so downstream tools cannot alter routing;
- Windows currently enforces a `policy_only` boundary and does not claim a full OS sandbox.

---
*Back to index: [../project-context.md](../project-context.md)*
