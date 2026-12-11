import { t } from "./i18n";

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
  if (!command) issues.push(t("gemini.local.issueInvalidEndpoint"));
  if (!input.mcpRunning) issues.push(t("gemini.local.issueMcpStopped"));
  if (input.authType === "bearer") issues.push(t("gemini.local.issueBearerUnsupported"));
  if (!input.authType) issues.push(t("gemini.local.issueAuthUnknown"));
  if (input.authType === "noauth") issues.push(t("gemini.local.issueNoauthWarning"));
  if (authSupported && !bridgePrepared) {
    issues.push(input.bridgeIssue?.trim() || t("gemini.local.issueBridgeUnprepared"));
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
  if (!input.publicEnabled) issues.push(t("gemini.cloud.issuePublicDisabled"));
  if (!validEndpoint) issues.push(t("gemini.cloud.issueInvalidEndpoint"));
  if (!input.mcpRunning) issues.push(t("gemini.cloud.issueMcpStopped"));
  if (input.authType !== "oauth") issues.push(t("gemini.cloud.issueRequireOauth"));
  if (input.configDirty) issues.push(t("gemini.cloud.issueConfigDirty"));
  if (input.publicHealth === "failed") issues.push(t("gemini.cloud.issueHealthFailed"));
  if (input.publicHealth === "unchecked") issues.push(t("gemini.cloud.issueHealthUnchecked"));
  return {
    validEndpoint,
    canCopy: input.publicEnabled && validEndpoint && !input.configDirty,
    ready: input.publicEnabled && validEndpoint && input.mcpRunning && input.authType === "oauth" &&
      !input.configDirty && input.publicHealth === "passed",
    issues,
  };
}
