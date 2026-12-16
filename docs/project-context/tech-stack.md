# Tech Stack

> This document lists only actual dependencies in the repository, not planned or unimplemented technologies.

## Overview

| Property | Current Value |
| --- | --- |
| App Version | `0.3.12` (source of truth: `package.json` and `src-tauri/Cargo.toml`) |
| Rust Edition | 2021 |
| Frontend Language | TypeScript |
| Desktop Framework | Tauri 2 |
| Frontend Framework | Vue 3 + Vue Router 4 |
| Build Tool | Vite 6 |

## Rust Core

| Technology | Purpose |
| --- | --- |
| `tauri` / `tauri-plugin-dialog` | Desktop shell, tray, IPC, file dialogs |
| `tokio` | Async runtime, networking, processes, files, and sessions |
| `axum` | Global MCP / OAuth HTTP server |
| `tower-http` | CORS |
| `reqwest` + rustls | Updates, health checks, HTTP requests |
| `serde` / `serde_json` | Config, tool schemas, state persistence |
| `jsonwebtoken` / `sha2` / `base64` | OAuth tokens and PKCE |
| `uuid` | IDs for Goals, Plans, Tasks, OAuth clients, etc. |
| `walkdir` / `glob` / `regex` | Workspace file discovery and search |
| `image` | Workspace image tool |
| `zip` / `flate2` / `tar` | Downloads and archive handling (`zip` uses minimal `deflate` feature only) |
| `std::fs::File::lock` (Rust >= 1.89) | Cross-process file locks and runtime coordination |
| `windows` / `libc` | Platform-specific capabilities |

The MCP protocol and tool schemas are maintained directly in Rust; the repository does not use `rmcp` or `git2` as core dependencies, and Git tools invoke controlled `git` commands.

## Connectivity & Runtime Modes

| Component | Purpose |
| --- | --- |
| MCP Streamable HTTP / native Rust `mcp-stdio` | Unified access for local and remote MCP harnesses, bridging over loopback HTTP |
| `sha2` / HMAC-SHA256 | Signed peer RPCs and replay protection |
| Linux `--no-default-features` | Standalone headless CLI / daemon with zero Tauri GUI, GTK, or WebKit dependencies |
| Unix Domain Socket / systemd | Linux local control bus and background service management |
| ScreenCaptureKit / macOS native FFI | Authorized screen observation and input (macOS only) |

## Frontend

| Technology | Purpose |
| --- | --- |
| `vue` 3 | UI, Composition API, and reactive state |
| `vue-router` 4 | Hash routing compatible with static Tauri builds |
| `@vitejs/plugin-vue` | Vue SFC compilation |
| `@tauri-apps/api` | Frontend-to-Tauri IPC |
| `@tauri-apps/plugin-dialog` | Native dialogs |
| `@lucide/vue` | Icons |
| Tailwind CSS 4 | Primary styling system paired with frosted-glass design tokens |
| TypeScript 5.6 + `vue-tsc` | Type checking (`noUnusedLocals` / `noUnusedParameters` / `noImplicitReturns` / `verbatimModuleSyntax`) |
| Biome + `knip` | Frontend/script static linting and dead-code detection |

## Package Management & Commands

The repository uses `pnpm` / `pnpm-lock.yaml` (with `pnpm-workspace.yaml`).

```bash
pnpm install --frozen-lockfile
pnpm run verify
pnpm run desktop
```

## CI

GitHub Actions currently runs on manual trigger (`workflow_dispatch`):

- Frontend check + production build;
- Rust fmt;
- Clippy `-D warnings`;
- Locked build;
- All-target Rust tests.

---
*Back to index: [../project-context.md](../project-context.md)*
