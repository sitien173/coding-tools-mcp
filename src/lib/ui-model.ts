export type StatusTone = "neutral" | "info" | "success" | "warning" | "danger";

const STATUS_LABELS: Record<string, string> = {
  running: "Running",
  executing: "Executing",
  in_progress: "In Progress",
  starting: "Starting",
  stopping: "Stopping",
  stopped: "Stopped",
  idle: "Idle",
  unknown: "Unknown",
  checking: "Checking",
  healthy: "Healthy",
  ok: "OK",
  success: "Success",
  error: "Error",
  failed: "Failed",
  blocked: "Blocked",
  pending: "Pending",
  active: "Active",
  paused: "Paused",
  draft: "Draft",
  completed: "Completed",
  awaiting_acceptance: "Pending Review",
  archived: "Archived",
  cancelled: "Cancelled",
  skipped: "Skipped",
  warning: "Needs Attention",
  compact: "Compact Dev",
  core: "Compatible Core",
  advanced: "Full Tools",
  "read-only": "Read-Only Tools",
  "compat-readonly-all": "Compatible Read-Only",
  trusted: "Trusted Commands",
  safe: "Restricted Safe",
  dangerous: "Full Command Access (Workspace)",
  verified: "Verified",
  stale: "Stale",
};

export function statusPresentation(value?: string): {
  label: string;
  tone: StatusTone;
} {
  const status = value?.toLowerCase() ?? "unknown";
  const tone: StatusTone = ["error", "failed", "blocked", "danger"].includes(status)
    ? "danger"
    : ["warning", "awaiting_acceptance", "paused"].includes(status)
      ? "warning"
      : ["completed", "ok", "success", "healthy"].includes(status)
        ? "success"
        : ["running", "executing", "in_progress", "starting", "stopping", "active", "checking"].includes(status)
          ? "info"
          : "neutral";
  return { label: STATUS_LABELS[status] ?? "Unknown Status", tone };
}

export const WORKSPACE_NAV = [
  { value: "overview", label: "Overview" },
  { value: "changes", label: "Changes" },
  { value: "history", label: "History" },
  { value: "diagnostics", label: "Diagnostics" },
  { value: "settings", label: "Settings" },
] as const;

export const SETTINGS_NAV = [
  { value: "general", label: "General" },
  { value: "connection", label: "MCP Connection" },
  { value: "execution", label: "AI Execution" },
  { value: "tools", label: "Network & Tools" },
  { value: "about", label: "About" },
] as const;

export function legacySettingsSection(section: string) {
  if (["gateway", "keys", "frp"].includes(section)) {
    return { section: "connection", panel: section };
  }
  if (section === "software") {
    return { section: "tools", panel: "software" };
  }
  return null;
}

/** Disabled access and missing measurements are not successful connectivity checks. */
export function connectionHealthPresentation(item: { ok: boolean; detail: string }) {
  if (item.detail.includes("Disabled")) {
    return { status: "stopped", label: "Disabled" };
  }
  if (item.detail.includes("Unchecked")) {
    return { status: "unknown", label: "Unchecked" };
  }
  return {
    status: item.ok ? "success" : "error",
    label: item.ok ? "Healthy" : "Failed",
  };
}

/** Only treat checks whose resolved presentation is `error` as actionable failures. */
export function isActionableHealthFailure(item: { ok: boolean; detail: string }): boolean {
  return !item.ok && connectionHealthPresentation(item).status === "error";
}
