
/** Gemini Apps only accepts a publicly reachable HTTPS Streamable HTTP MCP URL. */
export const GEMINI_APP_URL = "https://gemini.google.com/";
export const GEMINI_DEVELOPER_MODE_URL = "https://gemini.google.com/devmode";
/** Native Rust stdio-to-Streamable-HTTP bridge embedded in the desktop binary avoids slow npx cold starts and browser OAuth timeouts. */
export const GEMINI_LOCAL_DEFAULT_BIN = "~/.local/bin/coding-tools-mcp";
export const GEMINI_LOCAL_AUTH_FILE = "~/.local/share/coding-tools-mcp/gemini-stdio-auth.json";
export const GEMINI_LOCAL_SERVER_NAME = "Coding Tools MCP";

export interface GeminiLocalConnectionInput {
  localEndpoint: string;
  mcpRunning: boolean;
  authType: string | null;
  bridgeCommand?: string | null;
  binaryReady?: boolean;
  credentialsReady?: boolean;
  bridgeIssue?: string | null;
}

/** Only the running app's loopback listener may be used as a local command target. */
export function validGeminiLocalEndpoint(input: string): boolean {
  try {
    const url = new URL(input.trim());
    return url.protocol === "http:" &&
      (url.hostname === "127.0.0.1" || url.hostname === "localhost") &&
      !!url.port && url.pathname === "/mcp" && !url.search && !url.hash &&
      !url.username && !url.password;
  } catch {
    return false;
  }
}

export function geminiLocalCommand(localEndpoint: string, binaryPath?: string | null): string | null {
  if (!validGeminiLocalEndpoint(localEndpoint)) return null;
  const port = new URL(localEndpoint.trim()).port;
  const bin = binaryPath?.trim() || GEMINI_LOCAL_DEFAULT_BIN;
  const quotedBin = /\s/.test(bin) ? `"${bin}"` : bin;
  // Normalizing the endpoint prevents injecting arguments from user-editable URLs.
  return `${quotedBin} mcp-stdio http://127.0.0.1:${port}/mcp`;
}

export function assessGeminiLocalConnection(input: GeminiLocalConnectionInput) {
  const fallbackCommand = geminiLocalCommand(input.localEndpoint);
  const command = fallbackCommand ? (input.bridgeCommand?.trim() || fallbackCommand) : null;
  const authSupported = input.authType === "oauth" || input.authType === "noauth";
  const bridgePrepared = input.binaryReady !== false && input.credentialsReady !== false;
  const issues: string[] = [];
  if (!command) issues.push("Local MCP address must be an HTTP /mcp endpoint on 127.0.0.1 or localhost (with port).");
  if (!input.mcpRunning) issues.push("Start the Global MCP service first; the local bridge does not launch the desktop app by itself.");
  if (input.authType === "bearer") issues.push("Bearer mode is active; to avoid exposing secrets in the command, no config with a token is auto-generated. Use OAuth or configure a secure credentials file manually.");
  if (!input.authType) issues.push("Global MCP authentication mode has not loaded yet; refresh the connection status first.");
  if (input.authType === "noauth") issues.push("No-auth mode is active and only suitable for trusted local environments; OAuth is recommended.");
  if (authSupported && !bridgePrepared) {
    issues.push(input.bridgeIssue?.trim() || "Local bridge entry or OAuth credentials are not prepared yet; click \"Generate Credentials & Copy\".");
  }
  return {
    command,
    ready: !!command && input.mcpRunning && authSupported && bridgePrepared,
    canCopy: !!command && authSupported,
    needsPrepare: authSupported && !bridgePrepared,
    issues,
  };
}

export interface GeminiConnectionInput {
  endpoint: string;
  publicEnabled: boolean;
  mcpRunning: boolean;
  authType: string | null;
  publicHealth: "passed" | "failed" | "unchecked";
  configDirty: boolean;
}

function isPrivateIpv4(hostname: string): boolean {
  const parts = hostname.split(".").map(Number);
  if (parts.length !== 4 || parts.some((n) => !Number.isInteger(n) || n < 0 || n > 255)) return false;
  return parts[0] === 10 || parts[0] === 127 || parts[0] === 0 ||
    (parts[0] === 192 && parts[1] === 168) ||
    (parts[0] === 172 && parts[1] >= 16 && parts[1] <= 31) ||
    (parts[0] === 169 && parts[1] === 254);
}

export function validGeminiMcpEndpoint(input: string): boolean {
  try {
    const url = new URL(input.trim());
    const hostname = url.hostname.toLowerCase();
    return url.protocol === "https:" &&
      url.pathname === "/mcp" && !url.search && !url.hash &&
      !url.username && !url.password &&
      hostname !== "localhost" && !hostname.endsWith(".local") &&
      hostname !== "[::1]" && hostname !== "::1" &&
      !isPrivateIpv4(hostname);
  } catch {
    return false;
  }
}

export function assessGeminiConnection(input: GeminiConnectionInput) {
  const validEndpoint = validGeminiMcpEndpoint(input.endpoint);
  const issues: string[] = [];
  if (!input.publicEnabled) issues.push("Enable Public Connection first and configure Cloudflare, FRP, or your own HTTPS reverse proxy.");
  if (!validEndpoint) issues.push("A publicly reachable HTTPS /mcp URL is required; local or private network addresses cannot be used.");
  if (!input.mcpRunning) issues.push("Start the Global MCP service first.");
  if (input.authType !== "oauth") issues.push("Select OAuth under App Settings → Connection → Auth & Access Scope (hot-reloads automatically on save). Gemini custom apps prefer OAuth/DCR.");
  if (input.configDirty) issues.push("Public settings have unsaved changes; save and apply before copying the URL.");
  if (input.publicHealth === "failed") issues.push("Public health check failed; resolve the issue before connecting Gemini.");
  if (input.publicHealth === "unchecked") issues.push("Public endpoint not verified yet; run a health check in Connection Health first.");
  return {
    validEndpoint,
    canCopy: input.publicEnabled && validEndpoint && !input.configDirty,
    ready: input.publicEnabled && validEndpoint && input.mcpRunning && input.authType === "oauth" &&
      !input.configDirty && input.publicHealth === "passed",
    issues,
  };
}
