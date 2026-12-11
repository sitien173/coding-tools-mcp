import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { ask } from "@tauri-apps/plugin-dialog";
import {
  deleteUpstreamMcpServer,
  getUpstreamMcpOverview,
  importUpstreamMcpCandidates,
  listUpstreamMcpTakeoverBackups,
  parseUpstreamMcpJson,
  previewUpstreamMcpTakeover,
  restoreUpstreamMcpTakeoverBackup,
  saveUpstreamMcpServer,
  scanLocalUpstreamMcpClients,
  setUpstreamMcpGlobalSettings,
  setUpstreamMcpServerEnabled,
  setUpstreamMcpServerMode,
  syncAllUpstreamMcpServers,
  testAndSyncUpstreamMcpServer,
  updateUpstreamMcpDisabledTools,
  type HarnessTakeoverBackupRecord,
  type HarnessTakeoverPlanItem,
  type ImportedUpstreamCandidate,
  type ImportSelectionItem,
  type TakeoverConnectMode,
  type UpstreamExposeMode,
  type UpstreamMcpOverviewDto,
  type UpstreamServerOverviewDto,
} from "$lib/api/upstream-mcp";
import { showToast } from "$lib/stores/toast";
import { t } from "$lib/i18n";
import {
  buildSavePayloadFromDraft,
  buildUpstreamDraftFromConfig,
  createEmptyUpstreamDraft,
  transportLabel,
  upstreamStatusForPill,
  type ImportCandidateSelectionDraft,
  type KeyValueDraftRow,
  type UpstreamServerDraft,
} from "./upstream-draft";

export {
  createEmptyUpstreamDraft,
  transportLabel,
  upstreamStatusForPill,
  type ImportCandidateSelectionDraft,
  type KeyValueDraftRow,
  type UpstreamServerDraft,
};

export function useUpstreamMcp() {
  const loading = ref(true);
  const loadError = ref("");
  const overview = ref<UpstreamMcpOverviewDto | null>(null);
  const globalBusy = ref(false);
  const syncingAll = ref(false);
  const busyServerId = ref<string | null>(null);
  const testingServerId = ref<string | null>(null);

  // Editor modal
  const editorOpen = ref(false);
  const editorSaving = ref(false);
  const editorError = ref("");
  const editorDraft = ref<UpstreamServerDraft>(createEmptyUpstreamDraft());

  // Tools modal
  const toolsModalServerId = ref<string | null>(null);
  const toolsSaving = ref(false);
  const toolsModalServer = computed<UpstreamServerOverviewDto | null>(() => {
    if (!toolsModalServerId.value || !overview.value) return null;
    return overview.value.servers.find((s) => s.config.id === toolsModalServerId.value) ?? null;
  });

  // Import modal
  const importOpen = ref(false);
  const importTab = ref<"scan" | "json">("scan");
  const scanningClients = ref(false);
  const parsingJson = ref(false);
  const importingBusy = ref(false);
  const importError = ref("");
  const importJsonText = ref("");
  const scannedCandidates = ref<ImportedUpstreamCandidate[]>([]);
  const parsedCandidates = ref<ImportedUpstreamCandidate[]>([]);
  const candidateSelections = ref<Record<string, ImportCandidateSelectionDraft>>({});

  // Aggregate & Replace (Harness takeover) state
  const replaceSourceConfigs = ref(false);
  const takeoverConnectMode = ref<TakeoverConnectMode>("auto");
  const takeoverPreview = ref<HarnessTakeoverPlanItem[]>([]);
  const loadingTakeoverPreview = ref(false);
  const takeoverBackups = ref<HarnessTakeoverBackupRecord[]>([]);
  const restoringBackupId = ref<string | null>(null);

  const activeImportCandidates = computed(() =>
    importTab.value === "scan" ? scannedCandidates.value : parsedCandidates.value,
  );

  function buildCurrentImportSelections(): ImportSelectionItem[] {
    const out: ImportSelectionItem[] = [];
    for (const item of activeImportCandidates.value) {
      if (item.blockedReason) continue;
      const sel = candidateSelections.value[item.candidateId];
      if (!sel?.selected) continue;
      out.push({
        candidateId: item.candidateId,
        aliasOverride: sel.alias.trim() || item.suggestedAlias,
        exposeMode: sel.exposeMode,
        enabled: true,
      });
    }
    return out;
  }

  let previewSeq = 0;
  async function refreshTakeoverPreview() {
    if (!importOpen.value || importTab.value !== "scan" || !replaceSourceConfigs.value) {
      takeoverPreview.value = [];
      return;
    }
    const selections = buildCurrentImportSelections();
    if (!selections.length) {
      takeoverPreview.value = [];
      return;
    }
    const seq = ++previewSeq;
    loadingTakeoverPreview.value = true;
    try {
      const plans = await previewUpstreamMcpTakeover(selections, takeoverConnectMode.value);
      if (seq === previewSeq) {
        takeoverPreview.value = plans;
      }
    } catch (error) {
      if (seq === previewSeq) {
        takeoverPreview.value = [];
        importError.value = String(error);
      }
    } finally {
      if (seq === previewSeq) {
        loadingTakeoverPreview.value = false;
      }
    }
  }

  watch(
    () => [
      importOpen.value,
      importTab.value,
      replaceSourceConfigs.value,
      takeoverConnectMode.value,
      JSON.stringify(candidateSelections.value),
    ],
    () => {
      void refreshTakeoverPreview();
    },
  );

  const directToolsOverLimit = computed(() => {
    if (!overview.value) return false;
    return (
      overview.value.directToolsWarningThreshold > 0 &&
      overview.value.directExposedToolCount > overview.value.directToolsWarningThreshold
    );
  });

  function initSelections(items: ImportedUpstreamCandidate[]) {
    const next: Record<string, ImportCandidateSelectionDraft> = { ...candidateSelections.value };
    for (const item of items) {
      next[item.candidateId] = {
        selected: !item.blockedReason && !item.alreadyExistsAlias,
        alias: item.suggestedAlias,
        exposeMode: "direct",
      };
    }
    candidateSelections.value = next;
  }

  let refreshSeq = 0;
  let active = true;
  onBeforeUnmount(() => {
    active = false;
    refreshSeq += 1;
    previewSeq += 1;
  });

  async function refresh() {
    const seq = ++refreshSeq;
    loading.value = true;
    loadError.value = "";
    try {
      const [ov, backups] = await Promise.all([
        getUpstreamMcpOverview(),
        listUpstreamMcpTakeoverBackups().catch(() => [] as HarnessTakeoverBackupRecord[]),
      ]);
      if (!active || seq !== refreshSeq) return;
      overview.value = ov;
      takeoverBackups.value = backups;
    } catch (error) {
      if (active && seq === refreshSeq) {
        loadError.value = String(error);
      }
    } finally {
      if (active && seq === refreshSeq) {
        loading.value = false;
      }
    }
  }

  async function restoreBackup(record: HarnessTakeoverBackupRecord) {
    const confirmed = await ask(
      t("upstream.takeover.restoreConfirm", { source: record.sourceLabel, path: record.displayPath }),
      { title: t("upstream.takeover.restoreTitle"), kind: "warning" },
    );
    if (!confirmed) return;
    restoringBackupId.value = record.id;
    try {
      await restoreUpstreamMcpTakeoverBackup(record.id);
      takeoverBackups.value = await listUpstreamMcpTakeoverBackups();
      showToast(t("upstream.takeover.restoreSuccess", { source: record.sourceLabel }), { kind: "success" });
    } catch (error) {
      showToast(t("upstream.takeover.restoreFailed", { error: String(error) }), { kind: "error" });
    } finally {
      restoringBackupId.value = null;
    }
  }

  async function updateGlobalSettings(
    enabled: boolean,
    alwaysExposeProxyTools: boolean,
    options?: {
      exposePerServerProxyTools?: boolean;
      directToolsWarningThreshold?: number;
    },
  ) {
    globalBusy.value = true;
    try {
      overview.value = await setUpstreamMcpGlobalSettings(
        enabled,
        alwaysExposeProxyTools,
        options,
      );
      showToast(t("upstream.toast.globalSaved"), { kind: "success" });
    } catch (error) {
      showToast(t("upstream.toast.updateFailed", { error: String(error) }), { kind: "error" });
    } finally {
      globalBusy.value = false;
    }
  }

  function openCreateModal() {
    editorError.value = "";
    editorDraft.value = createEmptyUpstreamDraft();
    editorOpen.value = true;
  }

  function openEditModal(item: UpstreamServerOverviewDto) {
    editorError.value = "";
    editorDraft.value = buildUpstreamDraftFromConfig(item.config);
    editorOpen.value = true;
  }

  async function submitEditor(draft: UpstreamServerDraft) {
    editorSaving.value = true;
    editorError.value = "";
    try {
      const { server, secretPatch } = buildSavePayloadFromDraft(draft);
      const isNew = !server.id;
      overview.value = await saveUpstreamMcpServer(server, secretPatch);
      editorOpen.value = false;
      showToast(
        isNew
          ? t("upstream.toast.added", { name: server.name })
          : t("upstream.toast.saved", { name: server.name }),
        { kind: "success" },
      );
    } catch (error) {
      editorError.value = String(error);
    } finally {
      editorSaving.value = false;
    }
  }

  async function toggleServerEnabled(item: UpstreamServerOverviewDto, enabled: boolean) {
    busyServerId.value = item.config.id;
    try {
      overview.value = await setUpstreamMcpServerEnabled(item.config.id, enabled);
      showToast(
        enabled
          ? t("upstream.toast.enabled", { name: item.config.name })
          : t("upstream.toast.disabled", { name: item.config.name }),
        { kind: "success" },
      );
    } catch (error) {
      showToast(t("upstream.toast.toggleFailed", { error: String(error) }), { kind: "error" });
    } finally {
      busyServerId.value = null;
    }
  }

  async function switchServerMode(item: UpstreamServerOverviewDto, mode: UpstreamExposeMode) {
    if (item.config.exposeMode === mode) return;
    busyServerId.value = item.config.id;
    try {
      overview.value = await setUpstreamMcpServerMode(item.config.id, mode);
      showToast(
        mode === "proxy"
          ? t("upstream.toast.modeProxy", { name: item.config.name })
          : t("upstream.toast.modeDirect", { name: item.config.name }),
        { kind: "success" },
      );
    } catch (error) {
      showToast(t("upstream.toast.modeSwitchFailed", { error: String(error) }), { kind: "error" });
    } finally {
      busyServerId.value = null;
    }
  }

  async function testAndSyncServer(item: UpstreamServerOverviewDto) {
    testingServerId.value = item.config.id;
    try {
      const res = await testAndSyncUpstreamMcpServer(item.config.id);
      overview.value = await getUpstreamMcpOverview();
      if (res.ok) {
        showToast(
          t("upstream.toast.syncOk", {
            name: item.config.name,
            count: res.toolCount,
            latency: res.latencyMs,
          }),
          { kind: "success" },
        );
      } else {
        showToast(
          t("upstream.toast.syncError", {
            name: item.config.name,
            error: res.error ?? t("upstream.toast.unknownError"),
          }),
          { kind: "error" },
        );
      }
    } catch (error) {
      showToast(t("upstream.toast.testFailed", { error: String(error) }), { kind: "error" });
    } finally {
      testingServerId.value = null;
    }
  }

  async function syncAllEnabled() {
    syncingAll.value = true;
    try {
      const results = await syncAllUpstreamMcpServers();
      overview.value = await getUpstreamMcpOverview();
      const okCount = results.filter((r) => r.ok).length;
      const failCount = results.length - okCount;
      if (results.length === 0) {
        showToast(t("upstream.toast.syncAllEmpty"), { kind: "info" });
      } else if (failCount === 0) {
        showToast(t("upstream.toast.syncAllOk", { count: okCount }), { kind: "success" });
      } else {
        showToast(t("upstream.toast.syncAllPartial", { ok: okCount, fail: failCount }), { kind: "warning" });
      }
    } catch (error) {
      showToast(t("upstream.toast.syncAllFailed", { error: String(error) }), { kind: "error" });
    } finally {
      syncingAll.value = false;
    }
  }

  async function removeServer(item: UpstreamServerOverviewDto) {
    const confirmed = await ask(
      t("upstream.toast.removeConfirm", { name: item.config.name, alias: item.config.alias }),
      { title: t("upstream.toast.removeTitle"), kind: "warning" },
    );
    if (!confirmed) return;
    busyServerId.value = item.config.id;
    try {
      overview.value = await deleteUpstreamMcpServer(item.config.id);
      if (toolsModalServerId.value === item.config.id) {
        toolsModalServerId.value = null;
      }
      showToast(t("upstream.toast.removed", { name: item.config.name }), { kind: "success" });
    } catch (error) {
      showToast(t("upstream.toast.removeFailed", { error: String(error) }), { kind: "error" });
    } finally {
      busyServerId.value = null;
    }
  }

  function openToolsModal(item: UpstreamServerOverviewDto) {
    toolsModalServerId.value = item.config.id;
  }

  async function saveDisabledTools(
    serverId: string,
    disabledTools: string[],
    pinnedDirectTools?: string[],
  ) {
    toolsSaving.value = true;
    try {
      overview.value = await updateUpstreamMcpDisabledTools(
        serverId,
        disabledTools,
        pinnedDirectTools,
      );
      showToast(t("upstream.toast.toolsSaved"), { kind: "success" });
      toolsModalServerId.value = null;
    } catch (error) {
      showToast(t("upstream.toast.saveFailed", { error: String(error) }), { kind: "error" });
    } finally {
      toolsSaving.value = false;
    }
  }

  async function openImportModal(tab: "scan" | "json" = "scan") {
    importTab.value = tab;
    importError.value = "";
    replaceSourceConfigs.value = false;
    takeoverPreview.value = [];
    importOpen.value = true;
    if (tab === "scan") {
      await runLocalScan();
    }
  }

  async function runLocalScan() {
    scanningClients.value = true;
    importError.value = "";
    try {
      const items = await scanLocalUpstreamMcpClients();
      scannedCandidates.value = items;
      initSelections(items);
    } catch (error) {
      importError.value = String(error);
    } finally {
      scanningClients.value = false;
    }
  }

  async function runParseJson() {
    if (!importJsonText.value.trim()) {
      importError.value = t("upstream.import.pasteJsonRequired");
      return;
    }
    parsingJson.value = true;
    importError.value = "";
    try {
      const items = await parseUpstreamMcpJson(importJsonText.value);
      parsedCandidates.value = items;
      initSelections(items);
    } catch (error) {
      parsedCandidates.value = [];
      importError.value = String(error);
    } finally {
      parsingJson.value = false;
    }
  }

  function updateCandidateSelection<K extends keyof ImportCandidateSelectionDraft>(
    id: string,
    field: K,
    value: ImportCandidateSelectionDraft[K],
  ) {
    const existing = candidateSelections.value[id];
    if (!existing) return;
    candidateSelections.value = {
      ...candidateSelections.value,
      [id]: { ...existing, [field]: value },
    };
  }

  async function submitImport() {
    const selections = buildCurrentImportSelections();
    if (selections.length === 0) {
      importError.value = t("upstream.import.selectOneRequired");
      return;
    }
    const shouldReplace = importTab.value === "scan" && replaceSourceConfigs.value;
    if (shouldReplace) {
      const targetNames = takeoverPreview.value
        .map((p) => `${p.sourceLabel} (${p.displayPath})`)
        .join(t("common.listSeparator"));
      const confirmed = await ask(
        t("upstream.import.takeoverConfirm", {
          count: selections.length,
          targets: targetNames || t("upstream.import.selectedClientsFallback"),
        }),
        { title: t("upstream.import.takeoverConfirmTitle"), kind: "warning" },
      );
      if (!confirmed) return;
    }
    importingBusy.value = true;
    importError.value = "";
    try {
      const rawJson = importTab.value === "json" ? importJsonText.value : null;
      const res = await importUpstreamMcpCandidates(rawJson, selections, {
        replaceSourceConfigs: shouldReplace,
        connectMode: takeoverConnectMode.value,
      });
      overview.value = res.overview;
      if (shouldReplace) {
        takeoverBackups.value = await listUpstreamMcpTakeoverBackups().catch(() => takeoverBackups.value);
      }
      importOpen.value = false;
      importJsonText.value = "";
      parsedCandidates.value = [];
      replaceSourceConfigs.value = false;
      takeoverPreview.value = [];

      if (shouldReplace && res.replaceErrors.length > 0) {
        showToast(
          t("upstream.toast.importReplacePartial", {
            imported: res.importedCount,
            replaced: res.replacedFiles.length,
            error: res.replaceErrors[0],
          }),
          { kind: "warning" },
        );
      } else if (shouldReplace && res.replacedFiles.length > 0) {
        showToast(
          t("upstream.toast.importReplaceOk", {
            imported: res.importedCount,
            replaced: res.replacedFiles.length,
          }),
          { kind: "success" },
        );
      } else if (res.skipped.length > 0) {
        showToast(
          t("upstream.toast.importSkipped", {
            imported: res.importedCount,
            skipped: res.skipped.length,
          }),
          { kind: "warning" },
        );
      } else {
        showToast(t("upstream.toast.importOk", { imported: res.importedCount }), { kind: "success" });
      }
    } catch (error) {
      importError.value = String(error);
    } finally {
      importingBusy.value = false;
    }
  }

  onMounted(() => {
    void refresh();
  });

  return {
    loading,
    loadError,
    overview,
    globalBusy,
    syncingAll,
    busyServerId,
    testingServerId,
    directToolsOverLimit,
    editorOpen,
    editorSaving,
    editorError,
    editorDraft,
    toolsModalServerId,
    toolsModalServer,
    toolsSaving,
    importOpen,
    importTab,
    scanningClients,
    parsingJson,
    importingBusy,
    importError,
    importJsonText,
    activeImportCandidates,
    candidateSelections,
    replaceSourceConfigs,
    takeoverConnectMode,
    takeoverPreview,
    loadingTakeoverPreview,
    takeoverBackups,
    restoringBackupId,
    refresh,
    restoreBackup,
    updateGlobalSettings,
    openCreateModal,
    openEditModal,
    submitEditor,
    updateCandidateSelection,
    toggleServerEnabled,
    switchServerMode,
    testAndSyncServer,
    syncAllEnabled,
    removeServer,
    openToolsModal,
    saveDisabledTools,
    openImportModal,
    runLocalScan,
    runParseJson,
    submitImport,
  };
}
