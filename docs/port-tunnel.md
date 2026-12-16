# Temporary Port Tunneling (Unified Global Gateway)

## Current Implementation

Reuses only an already-enabled HTTPS Global Gateway with MCP auth enabled; it does not spawn extra Cloudflare/FRP processes or open new listening ports. In the desktop app (`Settings -> Expand Advanced Settings -> Permissions & Command Allowlist -> Temporary Port Tunneling`), the device owner grants one-time dynamic local port permission without manually listing ports. The policy and mappings live only in runtime memory, default to disabled, and are not restored across restarts. Default duration is 10 minutes (capped by the configured limit), and the owner can raise the cap up to 24 hours; across all clients on the same gateway, up to 5 active mappings are allowed with up to 16 concurrent proxied connections each. AI can pick a dev HTTP port, close mappings, and create new ones; closing or expiring frees the slot, each new mapping gets a fresh credential, and recreating does not extend an existing mapping's TTL. MCP cannot enable the policy or change the cap. Legacy explicit port-allowlist grants retain their original semantics; revoke and re-enable to switch to dynamic ports.

## MCP Usage

`port_tunnel` is a Gateway tool and does not go through `workspace_invoke`. Call `{"action":"capabilities"}` first to check availability. Example create call:

```json
{"action":"create","port":5173,"duration_minutes":10,"label":"Web preview","path_mode":"strip"}
```

Legacy allowlist grants still permit only explicitly approved ports.

`capabilities` returns `dynamic_ports`, `active_count`, `max_active`, `default_minutes`, and `max_minutes` so the AI can confirm available slots and duration before creating a tunnel. When switching ports, close unneeded mappings first before creating a new one; a client cannot modify another client's mapping and will not silently replace an existing link.

Returns `tunnel_id`, `public_url`, `base_path`, `port`, `remaining_seconds`, `requests`, `response_bytes`, `active_connections`, and `status`. Use `{"action":"list"}` to inspect your mappings, `{"action":"status","tunnel_id":"..."}` to check one, and `{"action":"close","tunnel_id":"..."}` to close it. OAuth isolates management by verified client identity; shared Bearer holders share a management identity, and trusted local loopback also shares one. Client-supplied session metadata is never used as an authorization identity.

Links contain a random capability token; anyone holding the link can access it, so never log or publish it. Only local `127.0.0.1` HTTP ports are proxied; arbitrary IPs, the gateway's own port, and sensitive ports (common databases, remote debuggers, etc.) are blocked. Sensitive-port protection cannot detect sensitive apps on arbitrary high ports, so dynamic grants are intended for trusted dev environments only. No separate tunnel provider is needed. The public URL must preserve the proper Host/authority and support `/p/` routing and HTTP Upgrade. Outer Upgrade handling depends on your existing Cloudflare/FRP/reverse-proxy configuration.

## Frontend App Compatibility

Default `strip` mode strips the `/p/<capability>/` prefix, supporting relative assets, HTTP request/response streaming, and same-target redirect rewriting from the local server. If the server must know its path prefix, use `path_mode:"preserve"` and configure the returned `base_path` as the framework base, SPA router basename, API path, and WebSocket/HMR path (restarting the dev server if needed). This mode passes the access path (including the capability token) to the local server, so avoid logging it. Do not rely on automatic root-absolute path rewriting; unknown root paths are never routed to arbitrary apps. Frameworks like Vite should configure HMR to use the public `wss` URL and prefix and allow opaque Origins; never disable all security checks to force compatibility. WebSocket tunneling is tested over loopback with real Upgrade, `vite-hmr` subprotocol, bidirectional frames, and revocation close; specific Vite versions and real-browser HMR still require verification.

Under a shared public domain, paths are not a security boundary. The proxy enforces CSP sandbox (without `allow-same-origin`), restricts subresources and connections to the mapped path, disables Worker/Service Worker, iframes, forms, and popups, blocks cross-target `Location` headers, strips `Cookie`/`Authorization`/MCP session/forwarded request headers, and strips non-allowlisted response headers such as `Set-Cookie`, `Refresh`, and `Service-Worker-Allowed`. For safety, cookie-based login, arbitrary same-origin scripts, OAuth callbacks, root-path auto-rewriting, and transparent hosting of untrusted sites are unsupported; browser sandboxing is not an OS/network sandbox and cannot guarantee complete isolation from existing same-origin Service Workers. Share only trusted dev previews, or use a dedicated preview domain when needed.

Lifecycle: closing, revoking authorization, stopping the gateway listener, or expiring all terminate active connections; if the public URL changes, old links are revoked, the UI updates to the new URL, and re-approval is required before creating new ones (no implicit renewal). Stats track HTTP response bytes and request counts (WebSocket traffic is excluded from HTTP byte totals). MCP management actions and lifecycle events are logged to the existing audit system without storing capability tokens.

## Vite / SPA Configuration Example

With `path_mode:"preserve"`, apply the returned `base_path` to your dev server and router. Example for Vite (verify against your Vite version):

```ts
// For temporary preview only; never commit real paths containing a capability token.
export default {
  base: process.env.PREVIEW_BASE_PATH || "/",
  server: {
    host: "127.0.0.1",
    hmr: process.env.PREVIEW_HOST
      ? { protocol: "wss", host: process.env.PREVIEW_HOST, clientPort: 443 }
      : undefined,
  },
};
```

Set `PREVIEW_BASE_PATH` to the returned `base_path` and `PREVIEW_HOST` to the public hostname (adjust `clientPort` for non-443 HTTPS endpoints), and align router basename, API requests, and dynamic imports to the same prefix. Never commit capability tokens to Git, analytics, or public logs. If the server already uses relative paths, `preserve` is unnecessary. Do not disable Vite's Host/token checks or rely on automatic HTML/JS root-path replacement. Sites needing cookie login or normal same-origin storage/Service Workers should use a dedicated trusted preview domain.

## Verification

`cargo test --manifest-path src-tauri/Cargo.toml --lib port_tunnel --locked` verifies owner isolation, TTL, concurrency limits, path and header credential stripping, loopback HTTP streaming, post-revocation buffer handling, real WebSocket Upgrade, and SPA preserved prefixes. Tests do not launch a real public tunnel; Windows/Linux and real reverse-proxy compatibility require device-side acceptance testing.
