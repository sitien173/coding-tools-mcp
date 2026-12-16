<script setup lang="ts">
import { ref, watch } from "vue";
import { useRoute } from "vue-router";
import { AlertTriangle, Download, Plus, RefreshCw } from "@lucide/vue";
import UpstreamImportModal from "$src/components/settings/UpstreamImportModal.vue";
import UpstreamServerEditorModal from "$src/components/settings/UpstreamServerEditorModal.vue";
import UpstreamServerListCard from "$src/components/settings/UpstreamServerListCard.vue";
import UpstreamTakeoverBackupsCard from "$src/components/settings/UpstreamTakeoverBackupsCard.vue";
import UpstreamToolsModal from "$src/components/settings/UpstreamToolsModal.vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import { useUpstreamMcp } from "$lib/upstream-mcp/use-upstream-mcp";

const {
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
  toggleServerEnabled,
  switchServerMode,
  testAndSyncServer,
  syncAllEnabled,
  removeServer,
  openToolsModal,
  saveDisabledTools,
  openImportModal,
  updateCandidateSelection,
  runLocalScan,
  runParseJson,
  submitImport,
} = useUpstreamMcp();

const thresholdInput = ref("25");
const showAdvanced = ref(false);
const route = useRoute();
const showBackups = ref(route.query.backups === "1");
watch(() => route.query.backups, value => { if (value === "1") showBackups.value = true; });

watch(
  () => overview.value?.directToolsWarningThreshold,
  (val) => {
    if (typeof val === "number") {
      thresholdInput.value = String(val);
    }
  },
  { immediate: true },
);

function saveThresholdInput() {
  if (!overview.value) return;
  const parsed = Number.parseInt(thresholdInput.value.trim(), 10);
  const clamped = Number.isNaN(parsed)
    ? overview.value.directToolsWarningThreshold
    : parsed <= 0
      ? 0
      : Math.max(5, Math.min(200, parsed));
  thresholdInput.value = String(clamped);
  if (clamped === overview.value.directToolsWarningThreshold) return;
  void updateGlobalSettings(overview.value.enabled, overview.value.alwaysExposeProxyTools, {
    exposePerServerProxyTools: overview.value.exposePerServerProxyTools,
    directToolsWarningThreshold: clamped,
  });
}
</script>

<template>
  <section id="settings-upstream-mcp" class="ui-stack" aria-label="MCP Hub">
    <div v-if="loadError" class="ui-banner ui-banner--warning" role="alert">
      <span>{{ `Failed to load MCP Hub status: ${loadError}` }}</span>
      <BaseButton variant="secondary" size="sm" @click="refresh">Retry</BaseButton>
    </div>

    <p v-else-if="loading && !overview" role="status" class="ui-muted">Loading upstream MCP configuration…</p>

    <template v-if="overview">
      <!-- Top Summary & Global Controls -->
      <GlassCard variant="focal">
        <div class="flex flex-col gap-4">
          <div class="flex flex-wrap items-start justify-between gap-3">
            <div class="grid flex-1 grid-cols-2 gap-3 sm:grid-cols-4">
              <div class="rounded-[var(--ui-radius-control)] border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-3 py-2.5">
                <div class="text-[11px] text-[var(--ui-text-muted)]">Mounted Upstreams</div>
                <div class="mt-0.5 font-mono text-lg font-semibold text-[var(--ui-text)]">
                  {{ overview.servers.filter((s) => s.config.enabled).length }}
                  <span class="text-xs font-normal text-[var(--ui-text-muted)]">/ {{ overview.servers.length }}</span>
                </div>
              </div>
              <div v-if="showAdvanced" class="rounded-[var(--ui-radius-control)] border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-3 py-2.5">
                <div class="text-[11px] text-[var(--ui-text-muted)]">Direct / Pinned Tools</div>
                <div class="mt-0.5 font-mono text-lg font-semibold text-[var(--ui-accent)]">
                  {{ overview.directExposedToolCount }}
                </div>
              </div>
              <div v-if="showAdvanced" class="rounded-[var(--ui-radius-control)] border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-3 py-2.5">
                <div class="text-[11px] text-[var(--ui-text-muted)]">Proxy Entry Tools</div>
                <div class="mt-0.5 font-mono text-lg font-semibold text-[var(--ui-text)]">
                  {{ overview.proxyFacadeToolCount + overview.proxyMetaToolCount }}
                  <span
                    v-if="overview.proxyFacadeToolCount > 0"
                    class="text-[11px] font-normal text-[var(--ui-text-muted)]"
                  >
                    {{ `(Facade ${overview.proxyFacadeToolCount} + Global ${overview.proxyMetaToolCount})` }}
                  </span>
                </div>
              </div>
              <div class="rounded-[var(--ui-radius-control)] border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-3 py-2.5">
                <div class="text-[11px] text-[var(--ui-text-muted)]">Total Exposed Tools</div>
                <div class="mt-0.5 font-mono text-lg font-semibold text-[var(--ui-text)]">
                  {{ overview.totalExposedToolCount }}
                  <span class="text-[11px] font-normal text-[var(--ui-text-muted)]">
                    {{ `(Built-in ${overview.builtinToolCount})` }}
                  </span>
                </div>
              </div>
            </div>
          </div>

          <div class="grid gap-3 border-t border-[var(--ui-line)] pt-3.5 sm:grid-cols-2">
            <ToggleSwitch
              :model-value="overview.enabled"
              :disabled="globalBusy"
              label="Enable MCP Aggregation Hub"
              description="When enabled, all clients connected to Global MCP can invoke enabled upstream MCP tools below"
              @update:model-value="
                updateGlobalSettings($event, overview.alwaysExposeProxyTools, {
                  exposePerServerProxyTools: overview.exposePerServerProxyTools,
                  directToolsWarningThreshold: overview.directToolsWarningThreshold,
                })
              "
            />
            <ToggleSwitch
              v-if="showAdvanced"
              :model-value="overview.exposePerServerProxyTools"
              :disabled="globalBusy || !overview.enabled"
              label="Generate per-server facade (<alias>__mcp) for proxied upstreams"
              description="Allows hosts that lazy-load by tool name (such as Antigravity) to recognize upstream servers directly—90 tools take only 1 slot"
              @update:model-value="
                updateGlobalSettings(overview.enabled, overview.alwaysExposeProxyTools, {
                  exposePerServerProxyTools: $event,
                  directToolsWarningThreshold: overview.directToolsWarningThreshold,
                })
              "
            />
            <ToggleSwitch
              v-if="showAdvanced"
              :model-value="overview.alwaysExposeProxyTools"
              :disabled="globalBusy || !overview.enabled"
              label="Always expose global proxy meta-tools"
              description="Keep mcp_upstream_list/tools/call available for keyword search even when all servers use Direct mode"
              @update:model-value="
                updateGlobalSettings(overview.enabled, $event, {
                  exposePerServerProxyTools: overview.exposePerServerProxyTools,
                  directToolsWarningThreshold: overview.directToolsWarningThreshold,
                })
              "
            />
            <div v-if="showAdvanced" class="flex items-center justify-between gap-3 rounded-[var(--ui-radius-control)] border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-3 py-2">
              <div class="min-w-0">
                <div class="text-xs font-medium text-[var(--ui-text)]">Direct Exposure Warning Threshold</div>
                <div class="text-[11px] text-[var(--ui-text-muted)]">
                  Default 25 (5–200); set 0 to disable warning (for native Lazy-only clients)
                </div>
              </div>
              <div class="flex shrink-0 items-center gap-1.5">
                <input
                  v-model="thresholdInput"
                  type="number"
                  min="0"
                  max="200"
                  :disabled="globalBusy || !overview.enabled"
                  aria-label="Direct Exposure Warning Threshold"
                  class="h-7 w-16 rounded-md border border-[var(--ui-line)] bg-[var(--ui-surface-raised)] px-2 text-right font-mono text-xs text-[var(--ui-text)] outline-none focus:border-[var(--ui-accent)]"
                  @blur="saveThresholdInput"
                  @keydown.enter.prevent="saveThresholdInput"
                />
              </div>
            </div>
          </div>

          <div
            v-if="directToolsOverLimit"
            class="flex items-start gap-2 rounded-[var(--ui-radius-control)] border border-[var(--ui-warning)]/30 bg-[var(--ui-warning-soft)] px-3 py-2 text-xs text-[var(--ui-warning)]"
          >
            <AlertTriangle :size="14" class="mt-0.5 shrink-0" />
            <span>
              {{ `Currently ${overview.directExposedToolCount} upstream tools are exposed directly/pinned (warning threshold ${overview.directToolsWarningThreshold}, total ${overview.totalExposedToolCount}). Too many direct tools may impact web AI client context. Consider switching large toolsets to Proxy mode and pinning only high-frequency tools in Tool Filter.` }}
            </span>
          </div>

          <div class="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--ui-line)] pt-3.5">
            <p v-if="showAdvanced" class="text-xs text-[var(--ui-text-muted)]">
              {{ 'Tip: Updating tools, switching modes, or pinning automatically pushes ' }}<code class="font-mono">tools/list_changed</code>; legacy clients without push support can refresh the MCP list manually.
            </p>
            <div class="flex flex-wrap items-center gap-2">
              <BaseButton variant="secondary" size="sm" @click="openImportModal('scan')">
                <Download :size="13" />
                Import Existing MCP
              </BaseButton>
              <BaseButton variant="ghost" size="sm" :aria-expanded="showAdvanced" @click="showAdvanced = !showAdvanced">{{ showAdvanced ? 'Simple Mode' : 'Advanced Settings' }}</BaseButton>
              <BaseButton
                v-if="showAdvanced"
                variant="secondary"
                size="sm"
                :busy="syncingAll"
                :disabled="!overview.servers.some((s) => s.config.enabled)"
                @click="syncAllEnabled"
              >
                <RefreshCw v-if="!syncingAll" :size="13" />
                {{ 'Test & Sync All' }}
              </BaseButton>
              <BaseButton variant="primary" size="sm" @click="openCreateModal">
                <Plus :size="13" />
                Add MCP
              </BaseButton>
            </div>
          </div>
        </div>
      </GlassCard>

      <!-- Server List -->
      <UpstreamServerListCard
        :advanced="showAdvanced"
        :servers="overview.servers"
        :global-enabled="overview.enabled"
        :busy-server-id="busyServerId"
        :testing-server-id="testingServerId"
        :direct-warning-threshold="overview.directToolsWarningThreshold"
        @create="openCreateModal"
        @open-import="openImportModal"
        @edit="openEditModal"
        @delete="removeServer"
        @toggle-enabled="toggleServerEnabled"
        @switch-mode="switchServerMode"
        @test-sync="testAndSyncServer"
        @open-tools="openToolsModal"
      />

      <!-- Harness Takeover Backups & One-Click Restore -->
      <BaseButton variant="secondary" :aria-expanded="showBackups" @click="showBackups = !showBackups">{{ showBackups ? 'Hide Config Backups' : 'Config Backups & Restore' }}</BaseButton>
      <UpstreamTakeoverBackupsCard
        v-if="showBackups"
        :backups="takeoverBackups"
        :restoring-backup-id="restoringBackupId"
        @restore="restoreBackup"
      />
    </template>

    <!-- Modals -->
    <UpstreamServerEditorModal
      :open="editorOpen"
      :initial-draft="editorDraft"
      :saving="editorSaving"
      :error="editorError"
      @close="editorOpen = false"
      @submit="submitEditor"
    />

    <UpstreamImportModal
      :open="importOpen"
      :tab="importTab"
      :scanning="scanningClients"
      :parsing="parsingJson"
      :importing="importingBusy"
      :error="importError"
      :json-text="importJsonText"
      :candidates="activeImportCandidates"
      :selections="candidateSelections"
      :replace-source-configs="replaceSourceConfigs"
      :connect-mode="takeoverConnectMode"
      :takeover-preview="takeoverPreview"
      :loading-takeover-preview="loadingTakeoverPreview"
      @close="importOpen = false"
      @update:tab="importTab = $event"
      @update:json-text="importJsonText = $event"
      @update:replace-source-configs="replaceSourceConfigs = $event"
      @update:connect-mode="takeoverConnectMode = $event"
      @update-selection="updateCandidateSelection($event.id, $event.field, $event.value)"
      @rescan="runLocalScan"
      @parse-json="runParseJson"
      @submit-import="submitImport"
    />

    <UpstreamToolsModal
      :server="toolsModalServer"
      :saving="toolsSaving"
      @close="toolsModalServerId = null"
      @save="saveDisabledTools"
    />
  </section>
</template>
