import type { PlanningStateDto, PlanDto } from "./api/planning";
import { t } from "./i18n";
import { en, type MessageKey } from "../locales/en";
import { zhCN } from "../locales/zh-CN";

export type StatusTone = "neutral" | "info" | "success" | "warning" | "danger";

const STATUS_KEYS: Record<string, MessageKey> = {
  running: "uiModel.status.running",
  executing: "uiModel.status.executing",
  in_progress: "uiModel.status.inProgress",
  starting: "uiModel.status.starting",
  stopping: "uiModel.status.stopping",
  stopped: "uiModel.status.stopped",
  idle: "uiModel.status.idle",
  unknown: "uiModel.status.unknown",
  checking: "uiModel.status.checking",
  healthy: "uiModel.status.healthy",
  ok: "uiModel.status.ok",
  success: "uiModel.status.success",
  error: "uiModel.status.error",
  failed: "uiModel.status.failed",
  blocked: "uiModel.status.blocked",
  pending: "uiModel.status.pending",
  active: "uiModel.status.active",
  paused: "uiModel.status.paused",
  draft: "uiModel.status.draft",
  completed: "uiModel.status.completed",
  awaiting_acceptance: "uiModel.status.awaitingAcceptance",
  archived: "uiModel.status.archived",
  cancelled: "uiModel.status.cancelled",
  skipped: "uiModel.status.skipped",
  warning: "uiModel.status.warning",
  compact: "uiModel.status.compact",
  core: "uiModel.status.core",
  advanced: "uiModel.status.advanced",
  "read-only": "uiModel.status.readOnly",
  "compat-readonly-all": "uiModel.status.compatReadonlyAll",
  trusted: "uiModel.status.trusted",
  safe: "uiModel.status.safe",
  dangerous: "uiModel.status.dangerous",
  verified: "uiModel.status.verified",
  stale: "uiModel.status.stale",
  direct: "uiModel.status.direct",
  plan: "uiModel.status.plan",
  goal: "uiModel.status.goal",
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
  const key = STATUS_KEYS[status];
  return { label: key ? t(key) : t("uiModel.status.fallback"), tone };
}

export function planProgress(plan: PlanDto | null | undefined) {
  const steps = plan?.steps ?? [];
  const completed = steps.filter((s) => s.status === "completed").length;
  const skipped = steps.filter((s) => s.status === "skipped").length;
  return {
    completed,
    skipped,
    total: steps.length,
    percent: steps.length ? Math.round(((completed + skipped) / steps.length) * 100) : 0,
    label: steps.length
      ? t("uiModel.planProgress.summary", {
          done: completed + skipped,
          total: steps.length,
          completed,
          skipped,
        })
      : t("uiModel.planProgress.empty"),
  };
}

export function taskFocus(state: PlanningStateDto | null | undefined) {
  const plan = state?.plans.find((p) => p.id === state.focus_plan_id) ?? null;
  const goal = state?.goals.find((g) => g.id === (plan ? plan.goal_id : state.focus_goal_id)) ?? null;
  const step =
    plan?.steps.find((s) => state?.execution.plan_id === plan.id && s.id === state.execution.step_id) ??
    plan?.steps.find((s) => s.status === "in_progress") ??
    null;
  return {
    plan,
    goal,
    step,
    title: plan?.title ?? goal?.title ?? t("uiModel.taskFocus.emptyTitle"),
    detail: plan && goal ? goal.title : (plan?.objective ?? goal?.objective ?? t("uiModel.taskFocus.emptyDetail")),
    progress: planProgress(plan),
  };
}

export const WORKSPACE_NAV = [
  { value: "overview", get label() { return t("uiModel.workspaceNav.overview"); } },
  { value: "planning", get label() { return t("uiModel.workspaceNav.planning"); } },
  { value: "changes", get label() { return t("uiModel.workspaceNav.changes"); } },
  { value: "history", get label() { return t("uiModel.workspaceNav.history"); } },
  { value: "diagnostics", get label() { return t("uiModel.workspaceNav.diagnostics"); } },
  { value: "settings", get label() { return t("uiModel.workspaceNav.settings"); } },
] as const;

export const SETTINGS_NAV = [
  { value: "general", get label() { return t("uiModel.settingsNav.general"); } },
  { value: "connection", get label() { return t("uiModel.settingsNav.connection"); } },
  { value: "execution", get label() { return t("uiModel.settingsNav.execution"); } },
  { value: "computer", get label() { return t("uiModel.settingsNav.computer"); } },
  { value: "tools", get label() { return t("uiModel.settingsNav.tools"); } },
  { value: "about", get label() { return t("uiModel.settingsNav.about"); } },
] as const;

export function legacySettingsSection(section: string) {
  if (["gateway", "keys", "frp", "lan"].includes(section)) {
    return { section: "connection", panel: section };
  }
  if (section === "software") {
    return { section: "tools", panel: "software" };
  }
  return null;
}

/** Disabled access and missing measurements are not successful connectivity checks. */
export function connectionHealthPresentation(item: { ok: boolean; detail: string }) {
  if (
    item.detail.includes(zhCN["uiModel.health.disabled"]) ||
    item.detail.includes(en["uiModel.health.disabled"])
  ) {
    return { status: "stopped", label: t("uiModel.health.disabled") };
  }
  if (
    item.detail.includes(zhCN["uiModel.health.unchecked"]) ||
    item.detail.includes(en["uiModel.health.unchecked"])
  ) {
    return { status: "unknown", label: t("uiModel.health.unchecked") };
  }
  return {
    status: item.ok ? "success" : "error",
    label: item.ok ? t("uiModel.health.healthy") : t("uiModel.health.failed"),
  };
}

/** Only treat checks whose resolved presentation is `error` as actionable failures. */
export function isActionableHealthFailure(item: { ok: boolean; detail: string }): boolean {
  return !item.ok && connectionHealthPresentation(item).status === "error";
}
