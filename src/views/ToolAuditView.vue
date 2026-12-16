<script setup lang="ts">
import { AlertTriangle, ChevronLeft, ChevronRight, FilterX, RefreshCw, RotateCcw, ShieldCheck } from "@lucide/vue";
import AuditFilterBar from "$src/components/audit/AuditFilterBar.vue";
import AuditOverviewAndRetention from "$src/components/audit/AuditOverviewAndRetention.vue";
import AuditRecordRow from "$src/components/audit/AuditRecordRow.vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import PageHeader from "$src/components/ui/PageHeader.vue";
import { useToolAudit } from "$lib/audit/use-tool-audit";

const {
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
  retentionPresets,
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
  formatTime,
  formatRelativeTime,
  formatDuration,
  formatBytes,
  authLabel,
  errorLabel,
} = useToolAudit();

const auditFormatters = {
  errorLabel,
  formatBytes,
  formatTime,
  formatRelativeTime,
  formatDuration,
  authLabel,
};
</script>

<template>
  <section class="page-scroll min-h-0 flex-1">
    <div class="tool-audit-page ui-page">
      <PageHeader
        kicker="Global Observability &amp; Security Audit"
        title="Tool Call Audit"
        description="Trace every tool call through the gateway, latency, and change impact; logs are persisted locally only."
      >
        <template #actions>
          <BaseButton variant="secondary" size="sm" :busy="loading" @click="loadAudit(0)">
            <RefreshCw v-if="!loading" :size="14" />
            <span>Refresh</span>
          </BaseButton>
        </template>
      </PageHeader>

      <div v-if="healthMessage" class="ui-banner ui-banner--warning text-sm" role="status">
        <AlertTriangle :size="18" class="mt-0.5 shrink-0 text-[var(--ui-warning)]" />
        <div class="min-w-0 flex-1">
          <p class="text-xs font-semibold text-[var(--ui-warning)]">Audit Log Write Warning</p>
          <p class="mt-0.5 text-xs leading-5 text-[var(--ui-text-secondary)]">
            {{ `${healthMessage} Note: tool calls continue executing normally; only writing some log entries to disk was deferred.` }}
          </p>
        </div>
      </div>

      <AuditOverviewAndRetention
        v-model:retention-modal-open="retentionModalOpen"
        v-model:retention-input="retentionInput"
        :total="total"
        :error-count="errorCount"
        :workspace-count="workspaceCount"
        :page-number="pageNumber"
        :page-count="pageCount"
        :success-rate="successRate"
        :selected-workspace-name="selectedWorkspaceName"
        :workspace-id="workspaceId"
        :retention-days="retentionDays"
        :retention-presets="retentionPresets"
        :saving-retention="savingRetention"
        @open-retention="openRetentionModal"
        @save-retention="saveRetention"
        @clear-records="clearRecords"
      />

      <GlassCard :padded="false" class="overflow-hidden">
        <AuditFilterBar
          v-model:query="query"
          v-model:outcome="outcome"
          v-model:workspace-id="workspaceId"
          v-model:tool-name="toolName"
          v-model:session-id="sessionId"
          v-model:from-date="fromDate"
          v-model:to-date="toDate"
          v-model:show-advanced-filters="showAdvancedFilters"
          :workspaces="workspaces"
          :outcome-segments="outcomeSegments"
          :time-presets="timePresets"
          :active-filters="activeFilters"
          :time-preset="timePreset"
          @apply="applyFilters"
          @reset="resetFilters"
          @select-time-preset="handleTimePresetChange"
        />

        <div
          v-if="loading && records.length === 0"
          class="flex min-h-[300px] flex-col items-center justify-center gap-3 text-sm text-[var(--ui-text-muted)]"
        >
          <div class="grid h-12 w-12 place-items-center rounded-2xl bg-[var(--ui-surface-subtle)]">
            <RefreshCw :size="20" class="animate-spin text-[var(--ui-accent)]" />
          </div>
          <p class="text-xs font-medium">Loading audit records…</p>
        </div>

        <div
          v-else-if="records.length === 0"
          class="flex min-h-[260px] flex-col items-center justify-center px-6 text-center"
        >
          <div class="mb-3 grid h-14 w-14 place-items-center rounded-full bg-[var(--ui-surface-subtle)] text-[var(--ui-text-muted)]">
            <FilterX v-if="activeFilters.length > 0" :size="24" />
            <ShieldCheck v-else :size="24" />
          </div>
          <p class="text-sm font-semibold text-[var(--ui-text)]">
            {{ activeFilters.length > 0 ? 'No matching audit records' : 'No tool call audit records yet' }}
          </p>
          <p class="mt-1.5 max-w-md text-xs leading-relaxed text-[var(--ui-text-muted)]">
            {{
              activeFilters.length > 0
                ? 'Try adjusting keywords, time range, or relaxing filters.'
                : 'When MCP clients invoke tools, latency, auth method, and change summaries appear here automatically.'
            }}
          </p>
          <BaseButton v-if="activeFilters.length > 0" variant="secondary" size="sm" class="mt-4" @click="resetFilters">
            <RotateCcw :size="13" /> Reset Filters
          </BaseButton>
        </div>

        <div v-else class="divide-y divide-[var(--ui-line)]">
          <AuditRecordRow
            v-for="record in records"
            :key="getRecordKey(record)"
            :record="record"
            :expanded="expandedKeys.has(getRecordKey(record))"
            :copied-key="expandedKeys.has(getRecordKey(record)) ? (copiedKey || null) : null"
            :workspace-name="record.workspaceId ? workspaceNames.get(record.workspaceId) || record.workspaceId : 'Global Route'"
            :formatters="auditFormatters"
            @toggle="toggleExpand(getRecordKey(record))"
            @filter-session="quickFilterBySession"
            @filter-tool="quickFilterByTool"
            @filter-workspace="quickFilterByWorkspace"
            @copy-text="copyText"
          />
        </div>

        <footer class="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-5 py-3.5">
          <div class="flex items-center gap-2 text-xs tabular-nums text-[var(--ui-text-muted)]">
            <span>
              {{ 'Showing ' }}<strong class="font-medium text-[var(--ui-text)]">{{ rangeStart }}–{{ rangeEnd }}</strong>{{ ' items' }}
            </span>
            <span>·</span>
            <span>
              {{ 'Total ' }}<strong class="font-medium text-[var(--ui-text)]">{{ total.toLocaleString() }}</strong>{{ ' records' }}
            </span>
          </div>

          <div class="flex items-center gap-2">
            <BaseButton variant="secondary" size="sm" :disabled="offset === 0 || loading" @click="loadAudit(Math.max(0, offset - PAGE_SIZE))">
              <ChevronLeft :size="14" /> Previous
            </BaseButton>

            <span class="min-w-16 text-center font-mono text-xs font-medium text-[var(--ui-text-secondary)]">
              {{ pageNumber }} / {{ pageCount }}
            </span>

            <BaseButton variant="secondary" size="sm" :disabled="offset + PAGE_SIZE >= total || loading" @click="loadAudit(offset + PAGE_SIZE)">
              Next <ChevronRight :size="14" />
            </BaseButton>
          </div>
        </footer>
      </GlassCard>

      <footer class="flex flex-wrap items-center justify-between gap-2 px-1 text-xs text-[var(--ui-text-muted)]">
        <p>Privacy note: only tool name, latency, and file change counts are stored locally; raw prompts and full response payloads are not saved.</p>
        <span class="shrink-0 font-mono text-[11px]">MCP Audit v2.5</span>
      </footer>
    </div>
  </section>
</template>
