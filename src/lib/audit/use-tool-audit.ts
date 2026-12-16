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
import { workspaces } from "$lib/stores/app";
import { showToast } from "$lib/stores/toast";

const AUDIT_PAGE_SIZE = 50;
const DEFAULT_RETENTION_DAYS = 30;
const MIN_RETENTION_DAYS = 1;
const MAX_RETENTION_DAYS = 365;
const COPY_FEEDBACK_MS = 1800;
const ONE_HOUR_MS = 3_600_000;
const ONE_DAY_MS = 86_400_000;

const RETENTION_PRESETS = [7, 14, 30, 90, 180, 365] as const;

const ERROR_CATEGORY_LABELS: Record<string, string> = {
  policy: "Blocked by Policy",
  permission: "Permission Denied",
  validation: "Validation Failed",
  not_found: "Not Found",
  runtime: "Runtime Error",
  storage: "Storage Failed",
  filesystem: "Filesystem Error",
  protocol: "Protocol Error",
  internal: "Internal Error",
  tool: "Tool Returned Error",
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
      text: record.clientId ? `OAuth · ${record.clientId}` : "OAuth · Anonymous Client",
      kind: "oauth",
    };
  }
  if (record.authMethod === "local_loopback") {
    return { text: "Local Loopback (No Auth)", kind: "none" };
  }
  if (record.authMethod === "shared_bearer") {
    return { text: "Shared Bearer", kind: "bearer" };
  }
  return { text: "No Auth", kind: "none" };
}

export function formatAuditErrorLabel(category: string | null): string {
  if (!category) return "Tool Execution Error";
  return ERROR_CATEGORY_LABELS[category] ?? category;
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
    { value: "", label: "All Outcomes" },
    { value: "success", label: "Success Only" },
    { value: "error", label: "Failed Only" },
  ]);

  const timePresets = computed(() => [
    { value: "all", label: "All Time" },
    { value: "1h", label: "Last 1 Hour" },
    { value: "today", label: "Today" },
    { value: "7d", label: "Last 7 Days" },
    { value: "30d", label: "Last 30 Days" },
    { value: "custom", label: "Custom" },
  ]);

  const workspaceNames = computed(() => new Map(workspaces.value.map((w) => [w.id, w.name])));
  const selectedWorkspaceName = computed(() => {
    if (!workspaceId.value) return "All Workspaces";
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
        label: `Query: ${query.value.trim()}`,
        clear: () => {
          query.value = "";
          applyFilters();
        },
      });
    }
    if (workspaceId.value) {
      list.push({
        id: "workspace",
        label: `Workspace: ${selectedWorkspaceName.value}`,
        clear: () => {
          workspaceId.value = "";
          applyFilters();
        },
      });
    }
    if (outcome.value) {
      list.push({
        id: "outcome",
        label: outcome.value === "success" ? "Outcome: Success Only" : "Outcome: Failed Only",
        clear: () => {
          outcome.value = "";
          applyFilters();
        },
      });
    }
    if (toolName.value.trim()) {
      list.push({
        id: "toolName",
        label: `Tool: ${toolName.value.trim()}`,
        clear: () => {
          toolName.value = "";
          applyFilters();
        },
      });
    }
    if (sessionId.value.trim()) {
      list.push({
        id: "sessionId",
        label: `Session: ${sessionId.value.trim().slice(0, 12)}…`,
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
        label: `Time: ${match?.label || timePreset.value}`,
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
        showToast(String(error), { title: "Failed to load audit records", kind: "error" });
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
    showToast("Session filter applied", { kind: "info", duration: 1600 });
  }

  function quickFilterByTool(name: string) {
    toolName.value = name;
    showAdvancedFilters.value = true;
    applyFilters();
    showToast(`Filtered by tool: ${name}`, { kind: "info", duration: 1600 });
  }

  function quickFilterByWorkspace(id: string) {
    workspaceId.value = id;
    applyFilters();
    showToast(`Filtered by workspace: ${workspaceNames.value.get(id) || id}`, { kind: "info", duration: 1600 });
  }

  function openRetentionModal() {
    retentionInput.value = retentionDays.value;
    retentionModalOpen.value = true;
  }

  async function saveRetention() {
    const days = Number(retentionInput.value);
    if (!Number.isInteger(days) || days < MIN_RETENTION_DAYS || days > MAX_RETENTION_DAYS) {
      showToast(`Retention period must be between ${MIN_RETENTION_DAYS} and ${MAX_RETENTION_DAYS} days.`, {
        title: "Invalid Retention Period",
        kind: "warning",
      });
      return;
    }
    savingRetention.value = true;
    try {
      retentionDays.value = await setToolAuditRetentionDays(days);
      retentionInput.value = retentionDays.value;
      retentionModalOpen.value = false;
      showToast(`Audit records will be retained for ${retentionDays.value} days.`, { kind: "success" });
      await loadAudit(0);
    } catch (error) {
      showToast(String(error), { title: "Failed to save retention policy", kind: "error" });
    } finally {
      savingRetention.value = false;
    }
  }

  async function clearRecords(scope: "workspace" | "all") {
    const scopedWorkspaceId = scope === "workspace" ? workspaceId.value : "";
    const scopeLabel = scope === "workspace" ? selectedWorkspaceName.value : "All workspaces and global calls";
    const confirmed = await ask(`Permanently deletes local audit records for [${scopeLabel}]. This cannot be undone.`, {
      title: "Clear Local Audit Records",
      kind: "warning",
      okLabel: "Delete Now",
      cancelLabel: "Cancel",
    });
    if (!confirmed) return;
    try {
      await clearToolAuditRecords(scopedWorkspaceId || undefined);
      expandedKeys.value = new Set();
      showToast("Audit records cleared.", { kind: "success" });
      await loadAudit(0);
    } catch (error) {
      showToast(String(error), { title: "Failed to clear audit records", kind: "error" });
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
