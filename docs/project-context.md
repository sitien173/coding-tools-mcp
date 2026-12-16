# Coding Tools MCP - Project Context

> This directory records verified codebase facts so developers and agents can restore architectural context quickly.

## Project Overview

| Property | Current Value |
| --- | --- |
| Project Name | Coding Tools MCP |
| Version | `0.3.12` |
| Desktop | Tauri 2 |
| Frontend | Vue 3 + Vue Router 4 + Tailwind CSS 4 + TypeScript |
| Backend | Rust 2021 + Tokio + Axum |
| Type | Local-first Cross-device AI Development Runtime + Desktop / Headless |
| Core Purpose | Let MCP-compatible models and harnesses share authorized workspaces, execution tools, and persistent context across local machines, peers, and cloud servers |

![Unified MCP and cross-device execution architecture](./images/mcp-federation.svg)

Upstream AI clients handle reasoning, tool selection, and task orchestration; this project provides unified execution, routing, state, and auditing without built-in model inference or autonomous multi-agent scheduling.

## Current Core Capabilities

- **Progressive Desktop UX**: first-run onboarding, project-first workspace dashboard, and dedicated AI connection and device management entry points; advanced settings expand on demand while search and legacy routes remain accessible. Project pages include prompts and a native terminal launcher.
- **Additive Local Client Setup**: detects existing configs for 7 client types, previews changes before appending Coding Tools MCP, and creates automatic backups with restore support; unlike takeover aggregation, existing servers are preserved.
- **Temporary Dev Preview**: once the device owner grants dynamic port permission, AI manages mappings autonomously via `port_tunnel` (up to 5 active mappings per gateway, 10 minutes default, up to 24 hours max) with owner-scoped authorization and automatic expiry cleanup.
- Single Global MCP connection managing multiple isolated workspaces, with cross-platform LAN peer pairing (macOS / Windows / Linux) and single-hop federated routing (`{device_id}:{workspace_id}` composite scopes and `device_list` discovery).
- **Global MCP Aggregation Hub (Upstream MCP Hub)**: aggregates external Stdio / Streamable HTTP / Legacy SSE MCP servers under one endpoint; per-upstream mode switches between direct prefix (`{alias}__{tool}`) and lazy proxy (`mcp_upstream_list` / `mcp_upstream_tools` / `mcp_upstream_call`), with per-tool filtering, isolated secret storage, one-click local client scanning and `mcpServers` JSON import, plus the headless `coding-tools-mcp upstream ...` CLI.
- Zero-GTK Linux headless binary target `coding-tools-mcp` (`--no-default-features`) with built-in `serve`/`status`/`reload`/`stop`/`workspace`/`upstream`/`lan`/`config`/`service` CLI, parent-directory `.git` auto-discovery, `0600` Unix socket local control bus, user/system `systemd` service management, and one-click installer `scripts/install-linux.sh`.
- Request-scoped `workspace_id` routing, compatible with persistent MCP session `workspace_select`.
- MCP Streamable HTTP and local loopback `mcp-stdio` headless bridge for desktop hosts like Gemini and Claude.
- Bearer / OAuth, PKCE S256, Dynamic Client Registration, and Refresh Tokens.
- Native macOS Computer Use (ScreenCaptureKit observation and controlled target-app input, with per-action approval for high-risk actions, client auditing, and cross-device `device_id` routing over LAN).
- File, patch, command, Git, image, and skill tools.
- Stable Tool API v2 aggregate management entry points.
- Direct / Plan / Goal modes with human acceptance.
- Planning / Harness Task / History execution state unified via Execution Ledger.
- Lossless in-project history under `docs/history-session/`.
- FRP / Cloudflare and Global Gateway (including single-tunnel LAN peer change-review snapshots via `/review/peer/{device_id}/{id}`).
- App-level shared secret storage, tool call audit logs (daily-partitioned JSONL, automatic retention cleanup, bidirectional cross-device audit logging), runtime logs, health checks, and usage stats.

## Documentation Index

- [Linux Headless Mode & Server Deployment Guide](./linux-headless.md)
- [General Harness & Local MCP Connection Guide](./harness-connectors.md)
- [Web Chat Client Connector Matrix](./web-chat-connectors.md)
- [Temporary Port Tunneling](./port-tunnel.md)
- [Host AI Terminal Authorization Design (Not Yet Implemented)](./host-terminal-design.md)
- [Tech Stack](./project-context/tech-stack.md)
- [Architecture](./project-context/architecture.md)
- [How to Develop](./project-context/how-to-develop.md)
- [How to Test](./project-context/how-to-test.md)
- [Code Graph Insights](./graph-insights/latest.md)
- [Design System](./design-system.md)
- [UI Page Structure](./ui/page-structure.json)
- [UI Component Catalog](./ui/component-catalog.json)

## Sources of Truth During Development

Priority from highest to lowest:

1. Current code and tests;
2. Current factual docs under `docs/project-context/`;
3. `docs/history-session/` is for session traceability only, not current runtime behavior.

Agent analysis and delivery prerequisites follow `AGENTS.md` and `.agents/skills/mcp-probe-kit/SKILL.md`.

The legacy `old/` Python / Actions / Desktop Client reference implementation has been removed from the repository; fixtures still used by Rust security and contract tests now live in `src-tauri/tests/fixtures/compliance/`.

---
*Facts updated: 2026-12-09*
