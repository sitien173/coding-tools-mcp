# Web Chat Client Connector Matrix

This guide covers web chat clients that support remote MCP connectors: ChatGPT, claude.ai, Grok, Gemini, and any generic MCP connector. Coding Tools MCP exposes local and authorized peer workspaces through a single Global MCP endpoint; this document summarizes public-endpoint setup differences across web clients. For desktop, CLI, or custom harnesses, see [General Harness Connection Guide](./harness-connectors.md).

> Connector capabilities (Dynamic Client Registration support, custom OAuth endpoints, etc.) evolve as products update. If a field is missing, follow the client's current UI and fall back to Bearer auth when needed.

## Prerequisites (All Clients)

1. Register at least one workspace on the entry device and start the MCP service from **Connect AI Clients** in the sidebar.
2. Select **Web & Remote Connection**, expand advanced connection settings as needed, enable an HTTPS public endpoint, and verify public MCP reachability.
3. When using OAuth, confirm that OAuth protected-resource and authorization-server metadata checks pass.

**Zero-setup recommendation: Cloudflare Quick Tunnel.** Select Cloudflare Quick Mode in Global MCP tunnel settings (no Cloudflare account required) to launch `cloudflared` and obtain an `https://<random>.trycloudflare.com` URL. Ideal for first-time setup and demos; for long-term use, configure an FRP fixed subdomain or a named Cloudflare Tunnel for a stable custom domain.

From the desktop app's **GPT Config** card you can copy:

| Field | Description |
| --- | --- |
| Public MCP URL | HTTPS URL ending in `/mcp` (used by all connectors) |
| OAuth Client ID / Client Secret | Static client credentials, needed only when the client does not support DCR |
| Auth Passcode | Passcode entered on the OAuth authorization page |
| Bearer Token | Used when Global MCP auth mode is set to Bearer Token |

The server supports OAuth Authorization Code + PKCE S256, Dynamic Client Registration (`/register`), and Refresh Tokens, as well as static Bearer tokens. The connector's auth method must match Global MCP settings.

## ChatGPT (MCP Connector)

See [README](../README.md#mcp-connector) for full steps. Highlights:

1. ChatGPT Settings -> Security -> enable Developer Mode.
2. Connectors -> New MCP Connector -> paste the Public MCP URL.
3. Authentication: clients supporting DCR use OAuth directly; for static OAuth, enter the Client ID / Secret from the desktop app and enter the Auth Passcode on the authorization page.
4. Open a new chat to verify the connection.

## claude.ai (Connectors)

1. claude.ai -> Settings -> Connector settings -> Add custom connector.
2. Enter the Public MCP URL (`https://.../mcp`).
3. Authentication: custom connectors on claude.ai use OAuth. If DCR is not supported in your version, use the static Client ID / Client Secret from the desktop app and enter the Auth Passcode on the authorization page. If OAuth is unavailable, switch Global MCP auth to Bearer Token and supply it in the connector's auth header.
4. Enable the connector in a chat and verify.

Note: claude.ai connectors validate OAuth callbacks and metadata strictly; make sure the public URL is reachable from claude.ai servers (the public MCP health check must pass).

## Grok

1. Add an MCP server in grok.com developer/connector settings (label varies by version; look for "MCP" or "Connectors").
2. Enter the Public MCP URL and configure auth the same way as ChatGPT: prefer OAuth (DCR or static client), or fall back to Bearer.

## Gemini

Coding Tools MCP's **Global MCP** serves both local Streamable HTTP and public HTTPS simultaneously — no second server is needed for Gemini. For Gemini interfaces that offer Local MCP / Cloud MCP, **Settings -> Connection -> Gemini App - MCP Connection** supports both modes. **Google's public documentation for Gemini web focuses on Cloud / HTTPS Custom apps**; Local MCP commands only work when the Gemini client can actually spawn local processes on your machine.

### Local MCP (Same Mac, No Public Tunnel Required)

1. Start Global MCP in Coding Tools MCP so the local URL shows `http://127.0.0.1:<port>/mcp`; OAuth is recommended.
2. In Coding Tools MCP's Gemini panel, select **Local MCP**, then click **Generate Credentials & Copy** (or **Copy Command**). The desktop app creates a space-free native hardlink entry at `~/.local/bin/coding-tools-mcp` (avoiding symlink resolution into `/Applications` that Gemini's sandbox may block) and in OAuth mode writes `0600` local credentials to `~/.local/share/coding-tools-mcp/gemini-stdio-auth.json`. Example command:

   ```sh
   ~/.local/bin/coding-tools-mcp mcp-stdio http://127.0.0.1:28765/mcp
   ```

   This uses the built-in native Rust `mcp-stdio` subcommand to forward stdio JSON-RPC directly to local HTTP `/mcp` with no Node.js/`npx` dependency and without stalling on an interactive browser OAuth flow during Gemini's ~5s startup timeout. The command itself contains no secrets.
3. In Gemini Custom Connected Apps, choose **Local MCP**, set Name to `Coding Tools MCP`, Description to `Local workspace management and development tools`, paste the copied command into Gemini's Command field, save, and call `workspace_list` to verify.
4. If Global MCP uses Bearer auth, the panel does not auto-generate a copyable command to avoid exposing the secret on the command line; switch to OAuth, No Auth (trusted local machine only), or Cloud MCP.

**Troubleshooting `MCP.MCPError code=4` on Local MCP import**:
- Gemini's default sandbox already allows reading `~/.local`, so the native bridge and `~/.local/share/coding-tools-mcp/gemini-stdio-auth.json` do not require opening `~/.mcp-auth`. If `code=4` still occurs, confirm **Global MCP is running** in Coding Tools MCP and that you have installed a build containing the `mcp-stdio` subcommand.
- If a custom sandbox restricts networking or `~/.local`, allow read access to `~/.local` and loopback access to `127.0.0.1` in Gemini's sandbox settings rather than disabling the sandbox or running `chmod 777`.

Local MCP call flow: `Gemini -> native mcp-stdio bridge -> 127.0.0.1:<port>/mcp -> Global MCP -> Workspace` (**no FRP or Cloudflare required**). If Gemini runs in a web sandbox or remote server and cannot spawn local binaries, use Cloud MCP instead.

### Cloud MCP (Gemini Web Custom apps)

**Eligibility**: Currently available in the US for personal Google accounts aged 18+ with Gemini set to English and **Keep Activity** enabled. Eligibility and rollout are controlled by Google; desktop readiness does not guarantee account eligibility.

1. In Coding Tools MCP (**Settings -> Connection**), set auth mode to **OAuth** and start/restart Global MCP. The server supports OAuth Authorization Code, PKCE S256, Dynamic Client Registration (DCR), and Refresh Tokens.
2. Under **MCP Endpoint & Public Connection**, enable Cloudflare, FRP, or an external HTTPS reverse proxy. Verify that the **Global MCP Public Endpoint** health check passes and copy the `https://<public-domain>/mcp` URL from the Gemini panel. Do not use LAN IPs, `http://localhost`, or URLs containing credentials or tokens.
3. Open [Gemini](https://gemini.google.com/) with an eligible personal Google account, go to **Settings -> Connected Apps -> Custom apps -> Add custom app**, and enter the MCP Server URL.
4. Prefer Google's **DCR + OAuth** flow and enter your Auth Passcode on the local MCP authorization page; if the UI requires manual OAuth credentials, copy the static Client ID/Secret from **Settings -> Auth Secrets** (never place secrets in URLs or commit them).
5. Enable the newly created app in a Gemini chat and send: `Please call workspace_list to list workspaces; do not guess workspace paths.` Once connected, the Gemini mobile app signed into the same Google account can use the connected app, though creating and managing connections is best done on the web.

For advanced diagnostics, open [Gemini Developer Mode](https://gemini.google.com/devmode) to inspect MCP tool schemas, auth errors, and request logs. If adding a custom app fails, check account eligibility and language settings first rather than disabling MCP security; if OAuth fails, verify OAuth metadata, DCR, and public URL consistency. Cloudflare Quick Tunnel URLs change after restarts and must be updated in Gemini.

References: [Google Gemini Custom Apps Help](https://support.google.com/gemini/answer/17209137), [Google Developer Mode](https://developers.google.com/connected-apps/mcp/dev-mode/usage).

## Generic Connector (Any Remote MCP Client)

| Setting | Value |
| --- | --- |
| Transport | Streamable HTTP |
| Endpoint | Public MCP URL (ending in `/mcp`) |
| Protocol Version | Server supports `2024-11-05`, `2025-03-26`, `2025-06-18`, `2025-11-25`, negotiated automatically per MCP spec |
| Authentication | OAuth 2.1 (Authorization Code + PKCE S256, DCR `/register`) or Bearer |
| Sessions | Supports persistent MCP sessions; stateless clients must pass `workspace_id` explicitly on project tool calls |

Metadata discovery endpoints:

```text
<public-url>/.well-known/oauth-authorization-server
<public-url>/.well-known/oauth-protected-resource
```

## Verification Prompt

After connecting, send this in a new chat with the connector enabled:

```text
Please call workspace_list first to list registered workspaces and their devices.
After I choose a workspace, pass workspace_id explicitly to server_info, get_default_cwd, and git_status,
and report the target device, default directory, and Git status.
```

Returning the target workspace details confirms the call path for that workspace. Succeeding on `workspace_list` alone does not verify remote command execution.

## Common Troubleshooting

| Symptom | Check First |
| --- | --- |
| Client cannot connect | Verify public MCP health check passes; URL is HTTPS ending in `/mcp`; tunnel is still running (Quick Tunnel URLs change on restart) |
| OAuth page won't open or callback fails | Confirm `/.well-known/oauth-authorization-server` is publicly reachable and client config comes from the same Global MCP endpoint |
| Auth succeeds but tool list is empty | Disconnect and reconnect the connector, or start a new chat; some clients cache old tool lists |
| 401 / `invalid_client` | Client lacks DCR and static Client ID/Secret are missing, or Bearer token does not match server config |
| Tool call timed out | Check desktop Logs to see if the request arrived; command tools default to a 30s timeout and accept `timeout_ms` |
