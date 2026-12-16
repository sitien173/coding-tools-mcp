import type { WorkspaceProfile } from "./types";

export type SearchCategory = "Workspaces" | "Settings" | "Pages & Actions" | string;

interface PrecomputedSearchIndex {
  titleVariants: string[];
  subVariants: string[];
  kwJoined: string;
  kwExact: Set<string>;
  haystack: string;
}

export interface GlobalSearchEntry {
  id: string;
  category: SearchCategory;
  title: string;
  subtitle: string;
  keywords: string[];
  badge?: string;
  to?: { path: string; query?: Record<string, string> };
  action?: "add-workspace" | "toggle-theme" | "compact-ui";
  /** Precomputed lowercase search fields to avoid per-keystroke allocations */
  _index?: PrecomputedSearchIndex;
}

function splitKeywords(raw: string): string[] {
  return raw
    .split(",")
    .map((part) => part.trim().toLowerCase())
    .filter(Boolean);
}

function computeSearchIndex(
  entry: Pick<GlobalSearchEntry, "title" | "subtitle" | "keywords">,
): PrecomputedSearchIndex {
  const titleVariants = [entry.title.toLowerCase()];
  const subVariants = [entry.subtitle.toLowerCase()];
  const keywordSet = new Set<string>(
    entry.keywords.flatMap((keyword) => splitKeywords(keyword)),
  );
  const lowerKeywords = [...keywordSet];
  const kwJoined = lowerKeywords.join(" ");
  return {
    titleVariants,
    subVariants,
    kwJoined,
    kwExact: new Set(lowerKeywords),
    haystack: [...titleVariants, ...subVariants, kwJoined].join(" "),
  };
}

export interface SettingsNavItem {
  id: string;
  section: "general" | "connection" | "execution" | "tools" | "about";
  panel?: string;
  readonly label: string;
  readonly subtitle: string;
  keywords: string[];
}

export interface SettingsNavGroup {
  readonly group: string;
  items: SettingsNavItem[];
}

export const SETTINGS_SIDEBAR_GROUPS: SettingsNavGroup[] = [
  {
    group: "Connection",
    items: [
      {
        id: "gateway",
        section: "connection",
        panel: "gateway",
        label: "Connect AI Clients",
        subtitle: "Start MCP, copy connection URLs, and configure public access and health checks",
        keywords: ["mcp", "gateway", "port", "cloudflare", "health", "endpoint", "public", "tunnel", "health check"],
      },
      {
        id: "upstream-mcp",
        section: "connection",
        panel: "upstream-mcp",
        label: "MCP Aggregation Hub",
        subtitle: "Mount external Stdio / HTTP / SSE MCP servers for direct or lazy-loaded proxy calls via one endpoint",
        keywords: ["mcp", "hub", "upstream", "proxy", "stdio", "sse", "http", "mcpServers", "aggregation", "aggregate", "import", "third-party"],
      },
      {
        id: "gemini",
        section: "connection",
        panel: "gemini",
        label: "Gemini Setup Guide",
        subtitle: "Gemini cloud HTTPS OAuth and local MCP stdio bridge setup guide",
        keywords: ["gemini", "google", "stdio", "local mcp", "bridge", "connected apps", "dcr"],
      },
      {
        id: "auth",
        section: "connection",
        panel: "auth",
        label: "Server Name & Access Control",
        subtitle: "Customize MCP server name, auth mode, local no-auth, and direct LAN access toggle",
        keywords: ["server name", "oauth", "bearer", "noauth", "lan", "127.0.0.1", "name", "custom", "no-auth", "allow lan access", "lan access"],
      },
      {
        id: "keys",
        section: "connection",
        panel: "keys",
        label: "Shared Auth Credentials",
        subtitle: "Manage OAuth Client ID / Secret and Bearer Token credentials",
        keywords: ["oauth", "client id", "client secret", "bearer", "token", "credentials", "password"],
      },
      {
        id: "frp",
        section: "connection",
        panel: "frp",
        label: "FRP Server Profiles",
        subtitle: "Add and edit self-hosted FRP server address, port, and subdomain settings",
        keywords: ["frp", "frpc", "tunneling", "server", "subdomain"],
      },
    ],
  },
  {
    group: "Execution & Desktop Control",
    items: [
      {
        id: "permissions",
        section: "execution",
        panel: "permissions",
        label: "Permissions & Command Allowlist",
        subtitle: "Default permission mode for new workspaces, allowed system commands, and global PATH",
        keywords: ["path", "permissions", "trusted", "safe", "allowlist", "whitelist", "commands", "env", "execution path"],
      },
      {
        id: "context",
        section: "execution",
        panel: "context",
        label: "AI Instructions & Skills",
        subtitle: "Global AI instruction prompts and local Skills / Agents scanning and selection",
        keywords: ["agents.md", "claude.md", "skills", "ai instructions", "inject", "prompt", "scan"],
      },
    ],
  },
  {
    group: "Network & Tools",
    items: [
      {
        id: "proxy",
        section: "tools",
        panel: "proxy",
        label: "Network Proxy",
        subtitle: "Configure system proxy or custom HTTP / HTTPS / SOCKS5 proxy address",
        keywords: ["http", "https", "socks5", "proxy", "network"],
      },
      {
        id: "software",
        section: "tools",
        panel: "software",
        label: "Built-in Tunnel Tools",
        subtitle: "Download, check, or update cloudflared and frpc client binaries on demand",
        keywords: ["cloudflared", "frpc", "binary", "components", "download", "install"],
      },
    ],
  },
  {
    group: "Preferences & System",
    items: [
      {
        id: "general",
        section: "general",
        label: "Appearance & Startup",
        subtitle: "Accent color theme, launch at login, lightweight autostart, and auto-restore MCP service",
        keywords: ["palette", "autostart", "appearance", "theme", "color", "accent", "startup", "login", "lightweight", "restore"],
      },
      {
        id: "about",
        section: "about",
        label: "About & Maintenance",
        subtitle: "Check for updates, sample and release WebView UI memory, and compact tray mode",
        keywords: ["github", "webview", "compact", "about", "version", "update", "memory", "release memory", "compact mode", "menu bar"],
      },
    ],
  },
];

export function workspaceNavigationGroups(showAdvanced: boolean, activeId: string) {
  const common = new Set(["overview", "changes", "history", "settings-project"]);
  const items = WORKSPACE_SIDEBAR_GROUPS.flatMap((group) => group.items);
  return [
    { group: "Daily Development", items: items.filter((item) => common.has(item.id)) },
    {
      group: "Advanced Configuration",
      items: items.filter((item) => !common.has(item.id) && (showAdvanced || item.id === activeId)),
    },
  ].filter((group) => group.items.length);
}

export interface WorkspaceSubNavItem {
  id: string;
  tab: "overview" | "changes" | "history" | "diagnostics" | "settings";
  panel?: "project" | "policy" | "context";
  readonly label: string;
  readonly subtitle: string;
  keywords: string[];
}

export const WORKSPACE_SIDEBAR_GROUPS: Array<{ readonly group: string; items: WorkspaceSubNavItem[] }> = [
  {
    group: "Development & Review",
    items: [
      {
        id: "overview",
        tab: "overview",
        label: "Workspace Overview",
        subtitle: "Git status and quick actions",
        keywords: ["git", "overview", "status", "branch"],
      },
      {
        id: "changes",
        tab: "changes",
        label: "Code Change Review",
        subtitle: "Uncommitted working tree files and AI before/after Diff snapshots",
        keywords: ["git", "diff", "changes", "code review"],
      },
      {
        id: "history",
        tab: "history",
        label: "Session History & Context",
        subtitle: "Archived checkpoints and cross-session context injection",
        keywords: ["history", "checkpoint", "sessions", "context"],
      },
      {
        id: "diagnostics",
        tab: "diagnostics",
        label: "Runtime Diagnostics & Logs",
        subtitle: "Workspace runtime event stream and terminal error troubleshooting",
        keywords: ["diagnostics", "log", "logs", "errors"],
      },
    ],
  },
  {
    group: "Workspace Configuration",
    items: [
      {
        id: "settings-project",
        tab: "settings",
        panel: "project",
        label: "Project Info & Protection",
        subtitle: "Display name, directory path, high-risk file protection, and workspace removal",
        keywords: ["chatgpt", "project", "path", "name", "high-risk", "protection", "remove", "prompt"],
      },
      {
        id: "settings-policy",
        tab: "settings",
        panel: "policy",
        label: "Execution Permissions & Commands",
        subtitle: "Tool profile, permission overrides, command allowlist, PATH, and local scripts",
        keywords: ["path", "compact", "permissions", "allowlist", "commands", "scripts", "profile"],
      },
      {
        id: "settings-context",
        tab: "settings",
        panel: "context",
        label: "AI Instructions & History Recording",
        subtitle: "Workspace-specific rules, skill source scanning, and history recording toggle",
        keywords: ["skills", "ai instructions", "scan", "record history"],
      },
    ],
  },
];

export function resolveActiveSettingsItemId(section: string, panel?: string): string {
  if (section === "connection") {
    if (panel === "health" || !panel || panel === "gateway") return "gateway";
    if (["upstream-mcp", "gemini", "auth", "keys", "frp"].includes(panel)) return panel;
    if (panel === "auth-scope") return "auth";
    if (panel === "gemini-connector") return "gemini";
    return "gateway";
  }
  if (section === "execution") {
    return panel === "context" ? "context" : "permissions";
  }
  if (section === "tools") {
    return panel === "software" ? "software" : "proxy";
  }
  if (section === "about") return "about";
  return "general";
}

function isOverviewBadge(entry: GlobalSearchEntry): boolean {
  return entry.badge === "Overview";
}

export function buildGlobalSearchEntries(
  workspaces: WorkspaceProfile[],
  options: { canCompact?: boolean } = {},
): GlobalSearchEntry[] {
  const entries: GlobalSearchEntry[] = [
    {
      id: "page-dashboard",
      category: "Pages & Actions",
      title: "Workbench Overview",
      subtitle: "View workspaces, recent sessions, and usage",
      keywords: ["dashboard", "home", "overview", "workbench", "page"],
      badge: "Page",
      to: { path: "/" },
    },
    {
      id: "page-audit",
      category: "Pages & Actions",
      title: "Tool Call Audit",
      subtitle: "Search global tool call records, latency, and retention policy",
      keywords: ["audit", "log", "logs", "call records", "call history", "page"],
      badge: "Page",
      to: { path: "/audit" },
    },
    {
      id: "action-add-workspace",
      category: "Pages & Actions",
      title: "Add New Workspace…",
      subtitle: "Select a local code repository directory and register it with Coding Tools MCP",
      keywords: ["workspace", "add", "new", "create", "import", "project", "repository", "action"],
      badge: "Action",
      action: "add-workspace",
    },
    {
      id: "action-toggle-theme",
      category: "Pages & Actions",
      title: "Toggle Light / Dark Theme",
      subtitle: "Switch global frosted glass light/dark appearance immediately",
      keywords: ["dark", "light", "theme", "theme switch", "action"],
      badge: "Action",
      action: "toggle-theme",
    },
  ];

  if (options.canCompact) {
    entries.push({
      id: "action-compact-ui",
      category: "Pages & Actions",
      title: "Enter Compact Mode (Free Main Window Memory)",
      subtitle: "Close the UI window while keeping background MCP service running in the macOS menu bar",
      keywords: ["compact", "compact mode", "background", "menu bar", "tray", "save memory", "action"],
      badge: "Action",
      action: "compact-ui",
    });
  }

  for (const group of SETTINGS_SIDEBAR_GROUPS) {
    for (const item of group.items) {
      entries.push({
        id: `settings-${item.id}`,
        category: "Settings",
        title: item.label,
        subtitle: item.subtitle,
        keywords: [...item.keywords, group.group],
        badge: group.group,
        to: {
          path: `/settings/${item.section}`,
          ...(item.panel ? { query: { panel: item.panel } } : {}),
        },
      });
    }
  }

  for (const ws of workspaces) {
    entries.push({
      id: `ws-${ws.id}`,
      category: "Workspaces",
      title: ws.name,
      subtitle: ws.path,
      keywords: [ws.name, ws.path, "workspace", "project", "overview"],
      badge: "Overview",
      to: { path: `/workspace/${ws.id}/overview` },
    });

    for (const group of WORKSPACE_SIDEBAR_GROUPS) {
      for (const sub of group.items) {
        if (sub.id === "overview") continue;
        entries.push({
          id: `ws-${ws.id}-${sub.id}`,
          category: "Workspaces",
          title: `${ws.name} · ${sub.label}`,
          subtitle: `${sub.subtitle} (${ws.path})`,
          keywords: [ws.name, ws.path, ...sub.keywords, group.group],
          badge: group.group,
          to: {
            path: `/workspace/${ws.id}/${sub.tab}`,
            ...(sub.panel ? { query: { panel: sub.panel } } : {}),
          },
        });
      }
    }
  }

  for (const entry of entries) {
    entry._index = computeSearchIndex(entry);
  }
  return entries;
}

// The full catalog remains indexed; only everyday setup appears before search.
const DEFAULT_FEATURED_SETTINGS_IDS = new Set([
  "settings-gateway",
  "settings-gemini",
  "settings-general",
]);

const BASIC_SETTINGS_IDS = new Set(["gateway", "gemini", "general", "about"]);

export function settingsNavigationGroups(showAdvanced: boolean, activeId: string, rawQuery = ""): SettingsNavGroup[] {
  const query = rawQuery.trim().toLowerCase();
  const all = SETTINGS_SIDEBAR_GROUPS.flatMap((group) => group.items);
  const matches = (item: SettingsNavItem) =>
    !query ||
    [item.label, item.subtitle, ...item.keywords].some((value) =>
      value.toLowerCase().includes(query),
    );
  const basic = all.filter((item) => BASIC_SETTINGS_IDS.has(item.id) && matches(item));
  const advanced = SETTINGS_SIDEBAR_GROUPS.map((group) => ({
    group: group.group,
    items: group.items.filter(
      (item) => !BASIC_SETTINGS_IDS.has(item.id) && matches(item) && (showAdvanced || !!query || item.id === activeId),
    ),
  })).filter((group) => group.items.length);
  return [...(basic.length ? [{ group: "Common Settings", items: basic }] : []), ...advanced];
}

export function filterGlobalSearchEntries(
  entries: GlobalSearchEntry[],
  rawQuery: string,
  limit = 24,
): GlobalSearchEntry[] {
  const q = rawQuery.trim().toLowerCase();
  if (!q) {
    // Default zero-query view: top quick pages/actions + primary workspaces + top settings
    const primary = entries.filter(
      (item) =>
        item.category === "Pages & Actions" ||
        (item.category === "Workspaces" && isOverviewBadge(item)) ||
        DEFAULT_FEATURED_SETTINGS_IDS.has(item.id),
    );
    return primary.slice(0, limit);
  }

  const tokens = q.split(/\s+/).filter(Boolean);
  const scored: Array<{ entry: GlobalSearchEntry; score: number }> = [];

  for (const entry of entries) {
    const idx = entry._index ?? computeSearchIndex(entry);
    if (!tokens.every((token) => idx.haystack.includes(token))) continue;

    let score = 0;
    for (const token of tokens) {
      if (idx.titleVariants.some((value) => value === token)) score += 120;
      else if (idx.titleVariants.some((value) => value.startsWith(token))) score += 80;
      else if (idx.titleVariants.some((value) => value.includes(token))) score += 50;
      if (idx.kwExact.has(token)) score += 60;
      else if (idx.kwJoined.includes(token)) score += 30;
      if (idx.subVariants.some((value) => value.includes(token))) score += 15;
    }
    // Prefer primary workspace overview over deep sub-tabs when query only names the workspace
    if (entry.category === "Workspaces" && isOverviewBadge(entry)) score += 12;
    if (entry.category === "Settings") score += 8;

    scored.push({ entry, score });
  }

  scored.sort((a, b) => b.score - a.score);
  return scored.slice(0, limit).map((item) => item.entry);
}
