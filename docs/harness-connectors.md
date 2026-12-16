# General Agent Harness & Local MCP Connection Guide

Coding Tools MCP decouples upstream AI clients from the actual execution environment. Any MCP-compatible harness can access multiple authorized local workspaces through a single endpoint without creating a separate connection per project.

## 1. Choose a Connection Method

| Use Case | Transport | Configuration |
| --- | --- | --- |
| Local CLI / desktop harness | stdio | Launch native `coding-tools-mcp mcp-stdio` bridge process |
| Harness with local HTTP support | Streamable HTTP | `http://127.0.0.1:<port>/mcp` |
| Remote or web AI | HTTPS / Streamable HTTP | Global MCP public URL with OAuth or Bearer |

Codex, Claude Code, Gemini CLI, OpenCode, and similar tools can connect via their MCP capabilities; exact config syntax, auth support, and tool compatibility depend on each client version and are not guaranteed to be end-to-end tested on every release.

## 2. Local stdio

For first-time desktop setup, open **Dashboard -> Get Started -> Connect AI Clients**. After starting MCP, click **Detect Local Clients** to scan existing configs for Codex, Claude Code, Claude Desktop, Cursor, Gemini CLI, Antigravity, and OpenCode, preview the addition, and confirm. This additive flow only appends Coding Tools MCP and preserves existing servers; already-configured, conflicting, unparseable, or externally modified files are never overwritten. Original files are backed up and can be restored from **Config Backups & Restore** in the MCP Aggregation Hub. If no config file is detected, use manual setup to copy the client snippet.

The global default command policy is `trusted`, and new workspaces inherit it to run workspace commands in native processes on the target device. This does not grant host-wide terminal access outside the workspace and does not bypass local temporary authorization for high-risk commands. Existing custom permissions are preserved.

The **Open Local Terminal** button in the workspace header opens a system terminal in the project directory for manual use (Terminal on macOS, Windows Terminal preferred on Windows, or an installed graphical terminal on Linux). It is strictly for manual user operation and is not an MCP host-terminal grant. On first launch with no projects, a skippable onboarding guide is shown; after connecting a client, you can confirm verification in the dashboard.

1. Start the Global MCP service in Coding Tools MCP.
2. In the desktop app's **Gemini App - MCP Connection** Local MCP panel, generate credentials and copy the command (OAuth recommended).
3. Register the server process in your stdio-capable harness. Generic example (actual fields vary by client):

```json
{
  "mcpServers": {
    "coding-tools": {
      "command": "/absolute/path/to/coding-tools-mcp",
      "args": ["mcp-stdio", "http://127.0.0.1:28765/mcp"]
    }
  }
}
```

Use your real binary path, port, and generated credentials, and never commit tokens or secrets to a repository. The bridge only accepts loopback HTTP `/mcp` URLs with an explicit port and needs no Node.js or public tunnel; the Global MCP service must remain running. In Bearer mode, automatic local bridge setup is only supported when local loopback unauthenticated access is enabled; otherwise use a compatible auth mode.

## 3. Local HTTP & Public HTTPS

Local clients that support Streamable HTTP can point directly at the loopback URL and configure credentials according to server auth settings. Cloud-hosted AI cannot reach your machine's `localhost`; use the Global MCP public HTTPS URL with OAuth or Bearer auth instead. See [Web Chat Client Connector Matrix](./web-chat-connectors.md).

## 4. Workspace Selection

Register projects locally first; for server deployments see [Linux Headless Guide](./linux-headless.md).

Recommended verification sequence after connecting:

1. `workspace_list`: discover registered workspaces.
2. Copy the target workspace ID.
3. Pass `workspace_id` explicitly to `server_info`, `git_status`, or other project tools to verify the target repository.
4. Clients with persistent MCP sessions can alternatively call `workspace_select` first, then invoke project tools.

If the target workspace is unclear, stop and verify workspace selection before proceeding.

## 5. Harness Usage Prompt

```text
Use Coding Tools MCP for project development.
Call workspace_list first to confirm the target device and workspace.
Pass workspace_id explicitly on every project tool call.
Use MCP tools for remote file, command, and Git operations instead of a local shell.
Run Quality Gate and inspect the diff after changes.
Save necessary History when finishing or handing off.
```

![Development workflow](./images/mcp-workflow.svg)

## 6. Aggregating External MCP Servers (Upstream MCP Hub)

Instead of duplicating `mcpServers` in every upstream AI client, mount external Stdio / Streamable HTTP / Legacy SSE MCP servers once in **Settings -> Expand Advanced Settings -> MCP Aggregation Hub** or via Linux CLI (`coding-tools-mcp upstream add / import / test`), and every connected client can share them. The hub shows common actions by default, with exposure mode and threshold settings expandable on demand:

- **Direct Mode (`direct`)**: upstream tools are prefixed as `{alias}__{tool}` (deduplicating overlaps such as `lightisle_get_health -> lightisle__get_health`) and normalized to cross-model-compatible <=64-character names in `tools/list`, ideal for small high-frequency toolsets.
- **Lazy Proxy Mode (`proxy`) & Pinned Direct Tools**: automatically generates a lightweight facade tool `{alias}__mcp` per proxied upstream (`action: search | call`, so lazy-loading hosts like Antigravity and Claude Code discover services immediately with one fewer round trip), while keeping `mcp_upstream_list`, `mcp_upstream_tools`, and `mcp_upstream_call` for cross-server search (descriptions and `initialize.instructions` dynamically list mounted upstreams). You can also **pin** select high-frequency tools directly in proxy mode (CLI: `coding-tools-mcp upstream tools <alias> --pin <tool>`) while keeping the rest proxied.
- **Live Change Notifications & Flexible Thresholds**: supports Streamable HTTP `GET /mcp` SSE and `mcp-stdio` forwarding of `notifications/tools/list_changed` so clients detect config changes, syncs, or pins in real time; the direct-tool warning threshold can be tuned or set to `0` to disable (CLI: `coding-tools-mcp upstream config --direct-threshold 0`).
- Both modes support per-tool disabling, unified Tool Audit logging (unwrapping `mcp_upstream_call` and `{alias}__mcp` calls tagged as `upstream:<alias>`), and isolated secret storage.
- **Aggregate & Replace (One-Click Takeover)**: when scanning local clients (Claude Desktop / Claude Code / Cursor / Antigravity / Gemini CLI / Codex / OpenCode), enable **Aggregate and replace original client config** (CLI: `coding-tools-mcp upstream import --scan --yes --replace`). Original files are backed up to `data/harness-backups/` before modification, replaced upstreams are removed, and a unified `coding-tools` entry is written (auto-selecting local HTTP or `mcp-stdio`, or selectable manually), with one-click restore anytime (CLI: `coding-tools-mcp upstream backups` / `restore <BACKUP_ID>`).

## 7. Boundaries & Security

- This project provides MCP execution infrastructure; it does not replace an upstream harness's model inference or agent loop, nor does it automatically take over its built-in editor or shell.
- Request-scoped workspace routing prevents session cross-talk, but is not concurrent-write locking for multiple agents; parallel edits to the same repository still require coordination.
- Local unauthenticated mode is intended only for trusted loopback environments; always enable authentication on public endpoints and use least-privilege accounts and workspace policies.

Back to [README](../README.md) · [Architecture](./project-context/architecture.md)
