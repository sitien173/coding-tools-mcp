import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { useRoute } from "vue-router";
import { ask } from "@tauri-apps/plugin-dialog";
import {
  clearToolAuditRecords,
  listToolAuditRecords,
  setToolAuditRetentionDays,
  type ToolAuditFilter,
  type ToolAuditRecord,
} from "$lib/api/tool-audit";
import { useClipboard } from "$lib/composables/use-clipboard";
import {
  formatBytes,
  formatDuration,
  formatFullDateTime,
  formatRelativeTime,
} from "$lib/formatters";
import { t } from "$lib/i18n";
import { workspaces } from "$lib/stores/app";
import { showToast } from "$lib/stores/toast";
import type { MessageKey } from "../../locales/en";

const AUDIT_PAGE_SIZE = 50;
const DEFAULT_RETENTION_DAYS = 30;
const MIN_RETENTION_DAYS = 1;
const MAX_RETENTION_DAYS = 365;
const COPY_FEEDBACK_MS = 1800;
const ONE_HOUR_MS = 3_600_000;
const ONE_DAY_MS = 86_400_000;

const RETENTION_PRESETS = [7, 14, 30, 90, 180, 365] as const;

const ERROR_CATEGORY_KEYS: Record<string, MessageKey> = {
  policy: "audit.errorCategory.policy",
  permission: "audit.errorCategory.permission",
  validation: "audit.errorCategory.validation",
  not_found: "audit.errorCategory.notFound",
  runtime: "audit.errorCategory.runtime",
  storage: "audit.errorCategory.storage",
  filesystem: "audit.errorCategory.filesystem",
  protocol: "audit.errorCategory.protocol",
  internal: "audit.errorCategory.internal",
  tool: "audit.errorCategory.tool",
};

function parseOptionalDate(value: string): number | undefined {
  if (!value) return undefined;
  const timestamp = new Date(value).getTime();
  return Number.isFinite(timestamp) ? timestamp : undefined;
}

function parseOptionalDateEnd(value: string): number | undefined {
  const timestamp = parseOptionalDate(value);
  return timestamp === undefined ? undefined : timestamp + 59_999;
}

export function formatAuditTime(timestampMs: number): string {
  return formatFullDateTime(timestampMs);
}

export function formatAuditRelativeTime(timestampMs: number): string {
  return formatRelativeTime(timestampMs);
}

export function formatAuditDuration(durationMs: number): string {
  return formatDuration(durationMs);
}

export function formatAuditBytes(bytes: number | null | undefined): string {
  return formatBytes(bytes);
}

export function formatAuditAuthLabel(record: ToolAuditRecord): { text: string; kind: "oauth" | "bearer" | "none" } {
  if (record.authMethod === "oauth") {
    return {
      text: record.clientId ? `OAuth · ${record.clientId}` : t("audit.auth.oauthAnonymous"),
      kind: "oauth",
    };
  }
  if (record.authMethod === "lan_peer") {
    return {
      text: t("audit.auth.lanPeer", { peer: record.sourcePeer || record.clientId || t("audit.auth.pairedNode") }),
      kind: "oauth",
    };
  }
  if (record.authMethod === "local_loopback") {
    return { text: t("audit.auth.localLoopback"), kind: "none" };
  }
  if (record.authMethod === "shared_bearer") {
    return { text: t("audit.auth.sharedBearer"), kind: "bearer" };
  }
  return { text: t("audit.auth.none"), kind: "none" };
}

export function formatAuditErrorLabel(category: string | null): string {
  if (!category) return t("audit.errorCategory.fallback");
  const key = ERROR_CATEGORY_KEYS[category];
  return key ? t(key) : category;
}

/** All filter, pagination and mutation state lives outside the visual console.
 * Only this composable calls the audit API; the view remains presentational.
 */
export function useToolAudit() {
  const PAGE_SIZE = AUDIT_PAGE_SIZE;
  const route = useRoute();
  const { copiedKey, copyText: copyToClipboard } = useClipboard(COPY_FEEDBACK_MS);

  const loading = ref(false);
  const savingRetention = ref(false);
  const records = shallowRef<ToolAuditRecord[]>([]);
  const total = ref(0);
  const errorCount = ref(0);
  const workspaceCount = ref(0);
  const offset = ref(0);
  const retentionDays = ref(DEFAULT_RETENTION_DAYS);
  const retentionInput = ref(DEFAULT_RETENTION_DAYS);
  const healthMessage = ref<string | null>(null);

  const query = ref("");
  const workspaceId = ref(typeof route.query.workspaceId === "string" ? route.query.workspaceId : "");
  const sessionId = ref("");
  const toolName = ref("");
  const outcome = ref<string>("");
  const timePreset = ref<string>("all");
  const fromDate = ref("");
  const toDate = ref("");
  const showAdvancedFilters = ref(false);

  const retentionModalOpen = ref(false);
  const expandedKeys = ref<Set<string>>(new Set());
  let loadSequence = 0;

  const outcomeSegments = computed(() => [
    { value: "", label: t("audit.outcome.all") },
    { value: "success", label: t("audit.outcome.success") },
    { value: "error", label: t("audit.outcome.error") },
  ]);

  const timePresets = computed(() => [
    { value: "all", label: t("audit.time.all") },
    { value: "1h", label: t("audit.time.1h") },
    { value: "today", label: t("audit.time.today") },
    { value: "7d", label: t("audit.time.7d") },
    { value: "30d", label: t("audit.time.30d") },
    { value: "custom", label: t("audit.time.custom") },
  ]);

  const workspaceNames = computed(() => new Map(workspaces.value.map((w) => [w.id, w.name])));
  const selectedWorkspaceName = computed(() => {
    if (!workspaceId.value) return t("audit.filter.allWorkspaces");
    return workspaceNames.value.get(workspaceId.value) || workspaceId.value;
  });

  const pageNumber = computed(() => Math.floor(offset.value / PAGE_SIZE) + 1);
  const pageCount = computed(() => Math.max(1, Math.ceil(total.value / PAGE_SIZE)));
  const rangeStart = computed(() => (total.value === 0 ? 0 : offset.value + 1));
  const rangeEnd = computed(() => Math.min(offset.value + PAGE_SIZE, total.value));

  const successRate = computed(() => {
    if (total.value === 0) return null;
    const succeeded = Math.max(0, total.value - errorCount.value);
    return Math.round((succeeded / total.value) * 1000) / 10;
  });

  const activeFilters = computed(() => {
    const list: Array<{ id: string; label: string; clear: () => void }> = [];
    if (query.value.trim()) {
      list.push({
        id: "query",
        label: t("audit.activeFilter.query", { q: query.value.trim() }),
        clear: () => {
          query.value = "";
          applyFilters();
        },
      });
    }
    if (workspaceId.value) {
      list.push({
        id: "workspace",
        label: t("audit.activeFilter.workspace", { name: selectedWorkspaceName.value }),
        clear: () => {
          workspaceId.value = "";
          applyFilters();
        },
      });
    }
    if (outcome.value) {
      list.push({
        id: "outcome",
        label: outcome.value === "success" ? t("audit.activeFilter.outcomeSuccess") : t("audit.activeFilter.outcomeError"),
        clear: () => {
          outcome.value = "";
          applyFilters();
        },
      });
    }
    if (toolName.value.trim()) {
      list.push({
        id: "toolName",
        label: t("audit.activeFilter.tool", { name: toolName.value.trim() }),
        clear: () => {
          toolName.value = "";
          applyFilters();
        },
      });
    }
    if (sessionId.value.trim()) {
      list.push({
        id: "sessionId",
        label: t("audit.activeFilter.session", { id: sessionId.value.trim().slice(0, 12) }),
        clear: () => {
          sessionId.value = "";
          applyFilters();
        },
      });
    }
    if (timePreset.value !== "all") {
      const match = timePresets.value.find((p) => p.value === timePreset.value);
      list.push({
        id: "timePreset",
        label: t("audit.activeFilter.time", { label: match?.label || timePreset.value }),
        clear: () => {
          timePreset.value = "all";
          fromDate.value = "";
          toDate.value = "";
          applyFilters();
        },
      });
    }
    return list;
  });

  watch(
    () => route.query.workspaceId,
    (value) => {
      const nextVal = typeof value === "string" ? value : "";
      if (workspaceId.value !== nextVal) {
        workspaceId.value = nextVal;
        void loadAudit(0);
      }
    },
  );

  function resolveTimeFilter(): { fromMs?: number; toMs?: number } {
    if (timePreset.value === "custom") {
      return {
        fromMs: parseOptionalDate(fromDate.value),
        toMs: parseOptionalDateEnd(toDate.value),
      };
    }
    const now = Date.now();
    if (timePreset.value === "1h") return { fromMs: now - ONE_HOUR_MS };
    if (timePreset.value === "today") {
      const today = new Date();
      today.setHours(0, 0, 0, 0);
      return { fromMs: today.getTime() };
    }
    if (timePreset.value === "7d") return { fromMs: now - 7 * ONE_DAY_MS };
    if (timePreset.value === "30d") return { fromMs: now - 30 * ONE_DAY_MS };
    return {};
  }

  function buildFilter(nextOffset: number): ToolAuditFilter {
    const time = resolveTimeFilter();
    return {
      workspaceId: workspaceId.value || undefined,
      fromMs: time.fromMs,
      toMs: time.toMs,
      sessionId: sessionId.value.trim() || undefined,
      toolName: toolName.value.trim() || undefined,
      outcome: outcome.value || undefined,
      search: query.value.trim() || undefined,
      offset: nextOffset,
      limit: PAGE_SIZE,
    };
  }

  async function loadAudit(nextOffset = offset.value) {
    const sequence = ++loadSequence;
    loading.value = true;
    try {
      const page = await listToolAuditRecords(buildFilter(nextOffset));
      if (sequence !== loadSequence) return;
      if (expandedKeys.value.size > 0) {
        expandedKeys.value = new Set();
      }
      records.value = page.records;
      total.value = page.total;
      errorCount.value = page.errorCount;
      workspaceCount.value = page.workspaceCount;
      offset.value = page.offset;
      retentionDays.value = page.retentionDays;
      retentionInput.value = page.retentionDays;
      healthMessage.value = page.healthMessage;
    } catch (error) {
      if (sequence === loadSequence) {
        showToast(String(error), { title: t("audit.toast.loadFailed"), kind: "error" });
      }
    } finally {
      if (sequence === loadSequence) loading.value = false;
    }
  }

  function applyFilters() {
    void loadAudit(0);
  }

  function handleTimePresetChange(preset: string) {
    timePreset.value = preset;
    if (preset !== "custom") {
      fromDate.value = "";
      toDate.value = "";
      applyFilters();
    } else {
      showAdvancedFilters.value = true;
    }
  }

  function resetFilters() {
    query.value = "";
    sessionId.value = "";
    toolName.value = "";
    outcome.value = "";
    timePreset.value = "all";
    fromDate.value = "";
    toDate.value = "";
    workspaceId.value = "";
    expandedKeys.value = new Set();
    void loadAudit(0);
  }

  function getRecordKey(record: ToolAuditRecord): string {
    return `${record.timestampMs}-${record.requestId || ""}-${record.toolName}`;
  }

  function toggleExpand(key: string) {
    const next = new Set(expandedKeys.value);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    expandedKeys.value = next;
  }

  async function copyText(text: string, key: string, label: string) {
    await copyToClipboard(text, { key, label, durationMs: COPY_FEEDBACK_MS });
  }

  function quickFilterBySession(id: string) {
    sessionId.value = id;
    showAdvancedFilters.value = true;
    applyFilters();
    showToast(t("audit.toast.sessionFilterSet"), { kind: "info", duration: 1600 });
  }

  function quickFilterByTool(name: string) {
    toolName.value = name;
    showAdvancedFilters.value = true;
    applyFilters();
    showToast(t("audit.toast.toolFilterSet", { name }), { kind: "info", duration: 1600 });
  }

  function quickFilterByWorkspace(id: string) {
    workspaceId.value = id;
    applyFilters();
    showToast(t("audit.toast.workspaceFilterSet", { name: workspaceNames.value.get(id) || id }), { kind: "info", duration: 1600 });
  }

  function openRetentionModal() {
    retentionInput.value = retentionDays.value;
    retentionModalOpen.value = true;
  }

  async function saveRetention() {
    const days = Number(retentionInput.value);
    if (!Number.isInteger(days) || days < MIN_RETENTION_DAYS || days > MAX_RETENTION_DAYS) {
      showToast(t("audit.toast.retentionInvalidBody", { min: MIN_RETENTION_DAYS, max: MAX_RETENTION_DAYS }), {
        title: t("audit.toast.retentionInvalidTitle"),
        kind: "warning",
      });
      return;
    }
    savingRetention.value = true;
    try {
      retentionDays.value = await setToolAuditRetentionDays(days);
      retentionInput.value = retentionDays.value;
      retentionModalOpen.value = false;
      showToast(t("audit.toast.retentionSaved", { days: retentionDays.value }), { kind: "success" });
      await loadAudit(0);
    } catch (error) {
      showToast(String(error), { title: t("audit.toast.retentionSaveFailed"), kind: "error" });
    } finally {
      savingRetention.value = false;
    }
  }

  async function clearRecords(scope: "workspace" | "all") {
    const scopedWorkspaceId = scope === "workspace" ? workspaceId.value : "";
    const scopeLabel = scope === "workspace" ? selectedWorkspaceName.value : t("audit.clearDialog.allWorkspacesLabel");
    const confirmed = await ask(t("audit.clearDialog.message", { scope: scopeLabel }), {
      title: t("audit.clearDialog.title"),
      kind: "warning",
      okLabel: t("audit.clearDialog.confirm"),
      cancelLabel: t("common.cancel"),
    });
    if (!confirmed) return;
    try {
      await clearToolAuditRecords(scopedWorkspaceId || undefined);
      expandedKeys.value = new Set();
      showToast(t("audit.toast.cleared"), { kind: "success" });
      await loadAudit(0);
    } catch (error) {
      showToast(String(error), { title: t("audit.toast.clearFailed"), kind: "error" });
    }
  }

  onMounted(() => {
    void loadAudit(0);
  });

  onBeforeUnmount(() => {
    loadSequence += 1;
  });

  return {
    workspaces,
    PAGE_SIZE,
    loading,
    savingRetention,
    records,
    total,
    errorCount,
    workspaceCount,
    offset,
    retentionDays,
    retentionInput,
    healthMessage,
    query,
    workspaceId,
    sessionId,
    toolName,
    outcome,
    timePreset,
    fromDate,
    toDate,
    showAdvancedFilters,
    retentionModalOpen,
    expandedKeys,
    copiedKey,
    workspaceNames,
    selectedWorkspaceName,
    pageNumber,
    pageCount,
    rangeStart,
    rangeEnd,
    successRate,
    outcomeSegments,
    timePresets,
    retentionPresets: RETENTION_PRESETS,
    activeFilters,
    loadAudit,
    applyFilters,
    handleTimePresetChange,
    resetFilters,
    getRecordKey,
    toggleExpand,
    copyText,
    quickFilterBySession,
    quickFilterByTool,
    quickFilterByWorkspace,
    openRetentionModal,
    saveRetention,
    clearRecords,
    formatTime: formatAuditTime,
    formatRelativeTime: formatAuditRelativeTime,
    formatDuration: formatAuditDuration,
    formatBytes: formatAuditBytes,
    authLabel: formatAuditAuthLabel,
    errorLabel: formatAuditErrorLabel,
  };
}
