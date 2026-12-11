import { t } from "./i18n";
import { en, type MessageKey } from "../locales/en";
import { zhCN } from "../locales/zh-CN";
import type { WorkspaceProfile } from "./types";

export type SearchCategory = string;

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
  keys?: MessageKey[];
  titleKey?: MessageKey;
  subtitleKey?: MessageKey;
  keywordKeys?: MessageKey[];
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

function bilingualTexts(key: MessageKey | undefined): string[] {
  if (!key) return [];
  return [en[key].toLowerCase(), zhCN[key].toLowerCase()];
}

function computeSearchIndex(
  entry: Pick<GlobalSearchEntry, "title" | "subtitle" | "keywords" | "keys" | "titleKey" | "subtitleKey" | "keywordKeys">,
): PrecomputedSearchIndex {
  const titleVariants = [...new Set([entry.title.toLowerCase(), ...bilingualTexts(entry.titleKey)])];
  const subVariants = [...new Set([entry.subtitle.toLowerCase(), ...bilingualTexts(entry.subtitleKey)])];

  const keywordSet = new Set<string>(entry.keywords.map((keyword) => keyword.toLowerCase()));
  const keywordKeySet = new Set<MessageKey>(entry.keywordKeys ?? []);
  for (const key of keywordKeySet) {
    for (const phrase of splitKeywords(en[key])) keywordSet.add(phrase);
    for (const phrase of splitKeywords(zhCN[key])) keywordSet.add(phrase);
  }

  const extraKeyTexts: string[] = [];
  for (const key of entry.keys ?? []) {
    if (key === entry.titleKey || key === entry.subtitleKey || keywordKeySet.has(key)) continue;
    extraKeyTexts.push(en[key].toLowerCase(), zhCN[key].toLowerCase());
  }

  const lowerKeywords = [...keywordSet, ...extraKeyTexts];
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
  section: "general" | "connection" | "execution" | "computer" | "tools" | "about";
  panel?: string;
  labelKey: MessageKey;
  subtitleKey: MessageKey;
  keywordsKey: MessageKey;
  readonly label: string;
  readonly subtitle: string;
  keywords: string[];
}

export interface SettingsNavGroup {
  groupKey?: MessageKey;
  readonly group: string;
  items: SettingsNavItem[];
}

function makeSettingsItem(
  item: Omit<SettingsNavItem, "label" | "subtitle">,
): SettingsNavItem {
  return {
    ...item,
    get label() {
      return t(item.labelKey);
    },
    get subtitle() {
      return t(item.subtitleKey);
    },
  };
}

function makeSettingsGroup(groupKey: MessageKey, items: SettingsNavItem[]): SettingsNavGroup {
  return {
    groupKey,
    get group() {
      return t(groupKey);
    },
    items,
  };
}

export const SETTINGS_SIDEBAR_GROUPS: SettingsNavGroup[] = [
  makeSettingsGroup("globalSearch.settingsGroup.connection", [
    makeSettingsItem({
      id: "gateway",
      section: "connection",
      panel: "gateway",
      labelKey: "globalSearch.settings.gateway.label",
      subtitleKey: "globalSearch.settings.gateway.subtitle",
      keywordsKey: "globalSearch.settings.gateway.keywords",
      keywords: ["mcp", "gateway", "port", "cloudflare", "health", "endpoint"],
    }),
    makeSettingsItem({
      id: "upstream-mcp",
      section: "connection",
      panel: "upstream-mcp",
      labelKey: "globalSearch.settings.upstreamMcp.label",
      subtitleKey: "globalSearch.settings.upstreamMcp.subtitle",
      keywordsKey: "globalSearch.settings.upstreamMcp.keywords",
      keywords: ["mcp", "hub", "upstream", "proxy", "stdio", "sse", "http", "mcpServers"],
    }),
    makeSettingsItem({
      id: "gemini",
      section: "connection",
      panel: "gemini",
      labelKey: "globalSearch.settings.gemini.label",
      subtitleKey: "globalSearch.settings.gemini.subtitle",
      keywordsKey: "globalSearch.settings.gemini.keywords",
      keywords: ["gemini", "google", "stdio", "local mcp", "bridge", "connected apps", "dcr"],
    }),
    makeSettingsItem({
      id: "auth",
      section: "connection",
      panel: "auth",
      labelKey: "globalSearch.settings.auth.label",
      subtitleKey: "globalSearch.settings.auth.subtitle",
      keywordsKey: "globalSearch.settings.auth.keywords",
      keywords: ["server name", "oauth", "bearer", "noauth", "lan", "127.0.0.1"],
    }),
    makeSettingsItem({
      id: "lan",
      section: "connection",
      panel: "lan",
      labelKey: "globalSearch.settings.lan.label",
      subtitleKey: "globalSearch.settings.lan.subtitle",
      keywordsKey: "globalSearch.settings.lan.keywords",
      keywords: ["pin", "easytier", "tailscale", "zerotier", "wireguard", "cidr"],
    }),
    makeSettingsItem({
      id: "lan-peers",
      section: "connection",
      panel: "lan-peers",
      labelKey: "globalSearch.settings.lanPeers.label",
      subtitleKey: "globalSearch.settings.lanPeers.subtitle",
      keywordsKey: "globalSearch.settings.lanPeers.keywords",
      keywords: ["mac mini", "windows", "peer"],
    }),
    makeSettingsItem({
      id: "keys",
      section: "connection",
      panel: "keys",
      labelKey: "globalSearch.settings.keys.label",
      subtitleKey: "globalSearch.settings.keys.subtitle",
      keywordsKey: "globalSearch.settings.keys.keywords",
      keywords: ["key", "secret", "token", "bearer", "client id"],
    }),
    makeSettingsItem({
      id: "frp",
      section: "connection",
      panel: "frp",
      labelKey: "globalSearch.settings.frp.label",
      subtitleKey: "globalSearch.settings.frp.subtitle",
      keywordsKey: "globalSearch.settings.frp.keywords",
      keywords: ["frp", "frps", "frpc", "subdomain"],
    }),
  ]),
  makeSettingsGroup("globalSearch.settingsGroup.execution", [
    makeSettingsItem({
      id: "permissions",
      section: "execution",
      panel: "permissions",
      labelKey: "globalSearch.settings.permissions.label",
      subtitleKey: "globalSearch.settings.permissions.subtitle",
      keywordsKey: "globalSearch.settings.permissions.keywords",
      keywords: ["command", "path"],
    }),
    makeSettingsItem({
      id: "context",
      section: "execution",
      panel: "context",
      labelKey: "globalSearch.settings.context.label",
      subtitleKey: "globalSearch.settings.context.subtitle",
      keywordsKey: "globalSearch.settings.context.keywords",
      keywords: ["instructions", "skills", "agents", "antigravity", "gemini", "claude", "cursor", "codex", "opencode"],
    }),
    makeSettingsItem({
      id: "computer-control",
      section: "computer",
      panel: "control",
      labelKey: "globalSearch.settings.computerControl.label",
      subtitleKey: "globalSearch.settings.computerControl.subtitle",
      keywordsKey: "globalSearch.settings.computerControl.keywords",
      keywords: ["computer use", "accessibility"],
    }),
    makeSettingsItem({
      id: "computer-audit",
      section: "computer",
      panel: "audit",
      labelKey: "globalSearch.settings.computerAudit.label",
      subtitleKey: "globalSearch.settings.computerAudit.subtitle",
      keywordsKey: "globalSearch.settings.computerAudit.keywords",
      keywords: ["computer use", "computer audit"],
    }),
  ]),
  makeSettingsGroup("globalSearch.settingsGroup.tools", [
    makeSettingsItem({
      id: "proxy",
      section: "tools",
      panel: "proxy",
      labelKey: "globalSearch.settings.proxy.label",
      subtitleKey: "globalSearch.settings.proxy.subtitle",
      keywordsKey: "globalSearch.settings.proxy.keywords",
      keywords: ["proxy", "socks5", "http", "7890"],
    }),
    makeSettingsItem({
      id: "software",
      section: "tools",
      panel: "software",
      labelKey: "globalSearch.settings.software.label",
      subtitleKey: "globalSearch.settings.software.subtitle",
      keywordsKey: "globalSearch.settings.software.keywords",
      keywords: ["cloudflared", "frpc", "software"],
    }),
  ]),
  makeSettingsGroup("globalSearch.settingsGroup.system", [
    makeSettingsItem({
      id: "general",
      section: "general",
      labelKey: "globalSearch.settings.general.label",
      subtitleKey: "globalSearch.settings.general.subtitle",
      keywordsKey: "globalSearch.settings.general.keywords",
      keywords: ["palette", "autostart"],
    }),
    makeSettingsItem({
      id: "about",
      section: "about",
      labelKey: "globalSearch.settings.about.label",
      subtitleKey: "globalSearch.settings.about.subtitle",
      keywordsKey: "globalSearch.settings.about.keywords",
      keywords: ["update", "webview"],
    }),
  ]),
];

export function workspaceNavigationGroups(showAdvanced: boolean, activeId: string) {
  const common = new Set(["overview", "planning", "changes", "history", "settings-project"]);
  const items = WORKSPACE_SIDEBAR_GROUPS.flatMap((group) => group.items);
  return [
    { group: t("globalSearch.workspaceGroup.daily"), items: items.filter((item) => common.has(item.id)) },
    {
      group: t("globalSearch.workspaceGroup.advanced"),
      items: items.filter((item) => !common.has(item.id) && (showAdvanced || item.id === activeId)),
    },
  ].filter((group) => group.items.length);
}

export interface WorkspaceSubNavItem {
  id: string;
  tab: "overview" | "planning" | "changes" | "history" | "diagnostics" | "settings";
  panel?: "project" | "policy" | "context";
  labelKey: MessageKey;
  subtitleKey: MessageKey;
  keywordsKey: MessageKey;
  readonly label: string;
  readonly subtitle: string;
  keywords: string[];
}

function makeWorkspaceItem(
  item: Omit<WorkspaceSubNavItem, "label" | "subtitle">,
): WorkspaceSubNavItem {
  return {
    ...item,
    get label() {
      return t(item.labelKey);
    },
    get subtitle() {
      return t(item.subtitleKey);
    },
  };
}

export const WORKSPACE_SIDEBAR_GROUPS: Array<{ groupKey: MessageKey; readonly group: string; items: WorkspaceSubNavItem[] }> = [
  {
    groupKey: "globalSearch.workspaceGroup.devAndReview",
    get group() {
      return t("globalSearch.workspaceGroup.devAndReview");
    },
    items: [
      makeWorkspaceItem({
        id: "overview",
        tab: "overview",
        labelKey: "globalSearch.workspace.overview.label",
        subtitleKey: "globalSearch.workspace.overview.subtitle",
        keywordsKey: "globalSearch.workspace.overview.keywords",
        keywords: ["overview"],
      }),
      makeWorkspaceItem({
        id: "planning",
        tab: "planning",
        labelKey: "globalSearch.workspace.planning.label",
        subtitleKey: "globalSearch.workspace.planning.subtitle",
        keywordsKey: "globalSearch.workspace.planning.keywords",
        keywords: ["planning", "goal", "plan"],
      }),
      makeWorkspaceItem({
        id: "changes",
        tab: "changes",
        labelKey: "globalSearch.workspace.changes.label",
        subtitleKey: "globalSearch.workspace.changes.subtitle",
        keywordsKey: "globalSearch.workspace.changes.keywords",
        keywords: ["changes", "diff", "git", "review"],
      }),
      makeWorkspaceItem({
        id: "history",
        tab: "history",
        labelKey: "globalSearch.workspace.history.label",
        subtitleKey: "globalSearch.workspace.history.subtitle",
        keywordsKey: "globalSearch.workspace.history.keywords",
        keywords: ["history", "checkpoint"],
      }),
      makeWorkspaceItem({
        id: "diagnostics",
        tab: "diagnostics",
        labelKey: "globalSearch.workspace.diagnostics.label",
        subtitleKey: "globalSearch.workspace.diagnostics.subtitle",
        keywordsKey: "globalSearch.workspace.diagnostics.keywords",
        keywords: ["diagnostics", "log"],
      }),
    ],
  },
  {
    groupKey: "globalSearch.workspaceGroup.config",
    get group() {
      return t("globalSearch.workspaceGroup.config");
    },
    items: [
      makeWorkspaceItem({
        id: "settings-project",
        tab: "settings",
        panel: "project",
        labelKey: "globalSearch.workspace.settingsProject.label",
        subtitleKey: "globalSearch.workspace.settingsProject.subtitle",
        keywordsKey: "globalSearch.workspace.settingsProject.keywords",
        keywords: ["chatgpt"],
      }),
      makeWorkspaceItem({
        id: "settings-policy",
        tab: "settings",
        panel: "policy",
        labelKey: "globalSearch.workspace.settingsPolicy.label",
        subtitleKey: "globalSearch.workspace.settingsPolicy.subtitle",
        keywordsKey: "globalSearch.workspace.settingsPolicy.keywords",
        keywords: ["path", "compact"],
      }),
      makeWorkspaceItem({
        id: "settings-context",
        tab: "settings",
        panel: "context",
        labelKey: "globalSearch.workspace.settingsContext.label",
        subtitleKey: "globalSearch.workspace.settingsContext.subtitle",
        keywordsKey: "globalSearch.workspace.settingsContext.keywords",
        keywords: ["skills"],
      }),
    ],
  },
];

export function resolveActiveSettingsItemId(section: string, panel?: string): string {
  if (section === "connection") {
    if (panel === "health" || !panel || panel === "gateway") return "gateway";
    if (["upstream-mcp", "gemini", "auth", "lan", "lan-peers", "keys", "frp"].includes(panel)) return panel;
    if (panel === "auth-scope") return "auth";
    if (panel === "gemini-connector") return "gemini";
    return "gateway";
  }
  if (section === "execution") {
    return panel === "context" ? "context" : "permissions";
  }
  if (section === "computer") {
    return panel === "audit" ? "computer-audit" : "computer-control";
  }
  if (section === "tools") {
    return panel === "software" ? "software" : "proxy";
  }
  if (section === "about") return "about";
  return "general";
}

function isCategory(entry: GlobalSearchEntry, key: "search.category.workspaces" | "search.category.settings" | "search.category.pagesAndActions"): boolean {
  return entry.category === en[key] || entry.category === zhCN[key] || entry.category === key;
}

function isOverviewBadge(entry: GlobalSearchEntry): boolean {
  return entry.badge === en["globalSearch.badge.overview"] || entry.badge === zhCN["globalSearch.badge.overview"];
}

export function buildGlobalSearchEntries(
  workspaces: WorkspaceProfile[],
  options: { canCompact?: boolean } = {},
): GlobalSearchEntry[] {
  const entries: GlobalSearchEntry[] = [
    {
      id: "page-dashboard",
      category: t("search.category.pagesAndActions"),
      title: t("globalSearch.page.dashboard.title"),
      subtitle: t("globalSearch.page.dashboard.subtitle"),
      titleKey: "globalSearch.page.dashboard.title",
      subtitleKey: "globalSearch.page.dashboard.subtitle",
      keywordKeys: ["globalSearch.page.dashboard.keywords"],
      keys: [
        "globalSearch.page.dashboard.title",
        "globalSearch.page.dashboard.subtitle",
        "globalSearch.page.dashboard.keywords",
        "globalSearch.badge.page",
      ],
      keywords: ["dashboard", "home"],
      badge: t("globalSearch.badge.page"),
      to: { path: "/" },
    },
    {
      id: "page-audit",
      category: t("search.category.pagesAndActions"),
      title: t("globalSearch.page.audit.title"),
      subtitle: t("globalSearch.page.audit.subtitle"),
      titleKey: "globalSearch.page.audit.title",
      subtitleKey: "globalSearch.page.audit.subtitle",
      keywordKeys: ["globalSearch.page.audit.keywords"],
      keys: [
        "globalSearch.page.audit.title",
        "globalSearch.page.audit.subtitle",
        "globalSearch.page.audit.keywords",
        "globalSearch.badge.page",
      ],
      keywords: ["audit", "log"],
      badge: t("globalSearch.badge.page"),
      to: { path: "/audit" },
    },
    {
      id: "action-add-workspace",
      category: t("search.category.pagesAndActions"),
      title: t("globalSearch.action.addWorkspace.title"),
      subtitle: t("globalSearch.action.addWorkspace.subtitle"),
      titleKey: "globalSearch.action.addWorkspace.title",
      subtitleKey: "globalSearch.action.addWorkspace.subtitle",
      keywordKeys: ["globalSearch.action.addWorkspace.keywords"],
      keys: [
        "globalSearch.action.addWorkspace.title",
        "globalSearch.action.addWorkspace.subtitle",
        "globalSearch.action.addWorkspace.keywords",
        "globalSearch.badge.action",
      ],
      keywords: ["workspace"],
      badge: t("globalSearch.badge.action"),
      action: "add-workspace",
    },
    {
      id: "action-toggle-theme",
      category: t("search.category.pagesAndActions"),
      title: t("globalSearch.action.toggleTheme.title"),
      subtitle: t("globalSearch.action.toggleTheme.subtitle"),
      titleKey: "globalSearch.action.toggleTheme.title",
      subtitleKey: "globalSearch.action.toggleTheme.subtitle",
      keywordKeys: ["globalSearch.action.toggleTheme.keywords"],
      keys: [
        "globalSearch.action.toggleTheme.title",
        "globalSearch.action.toggleTheme.subtitle",
        "globalSearch.action.toggleTheme.keywords",
        "globalSearch.badge.action",
      ],
      keywords: ["dark", "light", "theme"],
      badge: t("globalSearch.badge.action"),
      action: "toggle-theme",
    },
  ];

  if (options.canCompact) {
    entries.push({
      id: "action-compact-ui",
      category: t("search.category.pagesAndActions"),
      title: t("globalSearch.action.compactUi.title"),
      subtitle: t("globalSearch.action.compactUi.subtitle"),
      titleKey: "globalSearch.action.compactUi.title",
      subtitleKey: "globalSearch.action.compactUi.subtitle",
      keywordKeys: ["globalSearch.action.compactUi.keywords"],
      keys: [
        "globalSearch.action.compactUi.title",
        "globalSearch.action.compactUi.subtitle",
        "globalSearch.action.compactUi.keywords",
        "globalSearch.badge.action",
      ],
      keywords: ["compact"],
      badge: t("globalSearch.badge.action"),
      action: "compact-ui",
    });
  }

  for (const group of SETTINGS_SIDEBAR_GROUPS) {
    for (const item of group.items) {
      const keys: MessageKey[] = [item.labelKey, item.subtitleKey, item.keywordsKey];
      if (group.groupKey) keys.push(group.groupKey);
      entries.push({
        id: `settings-${item.id}`,
        category: t("search.category.settings"),
        title: item.label,
        subtitle: item.subtitle,
        titleKey: item.labelKey,
        subtitleKey: item.subtitleKey,
        keywordKeys: [item.keywordsKey],
        keys,
        keywords: [...item.keywords],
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
      category: t("search.category.workspaces"),
      title: ws.name,
      subtitle: ws.path,
      keywordKeys: ["globalSearch.workspace.keywords"],
      keys: ["globalSearch.workspace.keywords", "globalSearch.badge.overview"],
      keywords: [ws.name, ws.path, "workspace"],
      badge: t("globalSearch.badge.overview"),
      to: { path: `/workspace/${ws.id}/overview` },
    });

    for (const group of WORKSPACE_SIDEBAR_GROUPS) {
      for (const sub of group.items) {
        if (sub.id === "overview") continue;
        entries.push({
          id: `ws-${ws.id}-${sub.id}`,
          category: t("search.category.workspaces"),
          title: `${ws.name} · ${sub.label}`,
          subtitle: `${sub.subtitle} (${ws.path})`,
          titleKey: sub.labelKey,
          subtitleKey: sub.subtitleKey,
          keywordKeys: [sub.keywordsKey],
          keys: [sub.labelKey, sub.subtitleKey, sub.keywordsKey, group.groupKey],
          keywords: [ws.name, ws.path, ...sub.keywords],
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
  "settings-lan",
  "settings-lan-peers",
  "settings-general",
]);

const BASIC_SETTINGS_IDS = new Set(["gateway", "gemini", "lan", "lan-peers", "general", "about"]);

export function settingsNavigationGroups(showAdvanced: boolean, activeId: string, rawQuery = ""): SettingsNavGroup[] {
  const query = rawQuery.trim().toLowerCase();
  const all = SETTINGS_SIDEBAR_GROUPS.flatMap((group) => group.items);
  const matches = (item: SettingsNavItem) =>
    !query ||
    [
      item.label,
      item.subtitle,
      ...item.keywords,
      ...bilingualTexts(item.labelKey),
      ...bilingualTexts(item.subtitleKey),
      ...bilingualTexts(item.keywordsKey),
    ].some((value) => value.toLowerCase().includes(query));
  const basic = all.filter((item) => BASIC_SETTINGS_IDS.has(item.id) && matches(item));
  const advanced = SETTINGS_SIDEBAR_GROUPS.map((group) => ({
    groupKey: group.groupKey,
    group: group.group,
    items: group.items.filter(
      (item) => !BASIC_SETTINGS_IDS.has(item.id) && matches(item) && (showAdvanced || !!query || item.id === activeId),
    ),
  })).filter((group) => group.items.length);
  return [...(basic.length ? [{ group: t("globalSearch.settingsGroup.common"), items: basic }] : []), ...advanced];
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
        isCategory(item, "search.category.pagesAndActions") ||
        (isCategory(item, "search.category.workspaces") && isOverviewBadge(item)) ||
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
    if (isCategory(entry, "search.category.workspaces") && isOverviewBadge(entry)) score += 12;
    if (isCategory(entry, "search.category.settings")) score += 8;

    scored.push({ entry, score });
  }

  scored.sort((a, b) => b.score - a.score);
  return scored.slice(0, limit).map((item) => item.entry);
}
