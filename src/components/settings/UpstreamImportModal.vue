<script setup lang="ts">
import { computed, ref } from "vue";
import { AlertTriangle, ArrowRightLeft, ChevronDown, ChevronRight, FileJson, Lock, Radar } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import ModalDialog from "$src/components/ui/ModalDialog.vue";
import SegmentedControl from "$src/components/ui/SegmentedControl.vue";
import TextAreaField from "$src/components/ui/TextAreaField.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import type {
  HarnessTakeoverPlanItem,
  ImportedUpstreamCandidate,
  TakeoverConnectMode,
  UpstreamExposeMode,
} from "$lib/api/upstream-mcp";
import {
  transportLabel,
  type ImportCandidateSelectionDraft,
} from "$lib/upstream-mcp/use-upstream-mcp";
import { t } from "$lib/i18n";

const props = defineProps<{
  open: boolean;
  tab: "scan" | "json";
  scanning: boolean;
  parsing: boolean;
  importing: boolean;
  error: string;
  jsonText: string;
  candidates: ImportedUpstreamCandidate[];
  selections: Record<string, ImportCandidateSelectionDraft>;
  replaceSourceConfigs: boolean;
  connectMode: TakeoverConnectMode;
  takeoverPreview: HarnessTakeoverPlanItem[];
  loadingTakeoverPreview: boolean;
}>();

const emit = defineEmits<{
  close: [];
  "update:tab": [tab: "scan" | "json"];
  "update:jsonText": [value: string];
  "update:replaceSourceConfigs": [value: boolean];
  "update:connectMode": [value: TakeoverConnectMode];
  "update-selection": [
    payload: {
      id: string;
      field: keyof ImportCandidateSelectionDraft;
      value: ImportCandidateSelectionDraft[keyof ImportCandidateSelectionDraft];
    },
  ];
  rescan: [];
  "parse-json": [];
  "submit-import": [];
}>();

const TAB_ITEMS = computed(() => [
  { value: "scan", label: t("upstream.import.tabScan") },
  { value: "json", label: t("upstream.import.tabJson") },
]);

const CONNECT_MODE_ITEMS = computed(() => [
  { value: "auto", label: t("upstream.import.connectAuto") },
  { value: "http", label: t("upstream.import.connectHttp") },
  { value: "stdio", label: t("upstream.import.connectStdio") },
]);

const expandedPreviewKey = ref<string | null>(null);

const selectedCount = computed(
  () =>
    props.candidates.filter(
      (c) => !c.blockedReason && props.selections[c.candidateId]?.selected,
    ).length,
);

const hasBlockingPreviewWarning = computed(
  () =>
    props.tab === "scan" &&
    props.replaceSourceConfigs &&
    props.takeoverPreview.some((p) => p.effectiveMode === "http" && Boolean(p.warning)),
);

function setSelectionField<K extends keyof ImportCandidateSelectionDraft>(
  id: string,
  field: K,
  value: ImportCandidateSelectionDraft[K],
) {
  emit("update-selection", { id, field, value });
}
</script>

<template>
  <ModalDialog
    :open="open"
    :title="t('upstream.import.title')"
    :description="t('upstream.import.desc')"
    :dismissible="!importing"
    @close="emit('close')"
  >
    <div class="max-h-[72vh] space-y-4 overflow-y-auto pr-1">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <SegmentedControl
          :items="TAB_ITEMS"
          :model-value="tab"
          :aria-label="t('upstream.import.tabAria')"
          @update:model-value="emit('update:tab', $event as 'scan' | 'json')"
        />
        <BaseButton
          v-if="tab === 'scan'"
          variant="secondary"
          size="sm"
          :busy="scanning"
          @click="emit('rescan')"
        >
          <Radar v-if="!scanning" :size="13" />
          {{ t("upstream.import.rescan") }}
        </BaseButton>
      </div>

      <div v-if="tab === 'json'" class="space-y-2">
        <TextAreaField
          :model-value="jsonText"
          :label="t('upstream.import.jsonLabel')"
          placeholder='{&#10;  "mcpServers": {&#10;    "github": { "command": "npx", "args": ["-y", "@modelcontextprotocol/server-github"] }&#10;  }&#10;}'
          :rows="6"
          @update:model-value="emit('update:jsonText', $event)"
        />
        <div class="flex justify-end">
          <BaseButton variant="secondary" size="sm" :busy="parsing" @click="emit('parse-json')">
            <FileJson v-if="!parsing" :size="13" />
            {{ t("upstream.import.parseJson") }}
          </BaseButton>
        </div>
      </div>

      <div
        v-if="error"
        role="alert"
        class="rounded-[var(--ui-radius-control)] border border-[var(--ui-danger)]/30 bg-[var(--ui-danger-soft)] px-3 py-2 text-xs text-[var(--ui-danger)]"
      >
        {{ error }}
      </div>

      <p v-if="tab === 'scan' && scanning" class="py-6 text-center text-xs text-[var(--ui-text-muted)]">
        {{ t("upstream.import.scanning") }}
      </p>

      <p
        v-else-if="!candidates.length"
        class="rounded-[var(--ui-radius-control)] border border-dashed border-[var(--ui-line)] py-6 text-center text-xs text-[var(--ui-text-muted)]"
      >
        {{ tab === 'scan' ? t("upstream.import.emptyScan") : t("upstream.import.emptyJson") }}
      </p>

      <div v-else class="space-y-2.5">
        <div
          v-for="item in candidates"
          :key="item.candidateId"
          class="rounded-[var(--ui-radius-control)] border p-3 transition"
          :class="
            item.blockedReason
              ? 'border-[var(--ui-danger)]/25 bg-[var(--ui-surface-subtle)] opacity-65'
              : selections[item.candidateId]?.selected
                ? 'border-[var(--ui-accent)]/50 bg-[var(--ui-accent-soft)]/30'
                : 'border-[var(--ui-line)] bg-[var(--ui-surface-subtle)]'
          "
        >
          <div class="flex items-start gap-2.5">
            <input
              type="checkbox"
              class="mt-1 h-4 w-4 accent-[var(--ui-accent)]"
              :disabled="Boolean(item.blockedReason)"
              :checked="Boolean(!item.blockedReason && selections[item.candidateId]?.selected)"
              @change="setSelectionField(item.candidateId, 'selected', ($event.target as HTMLInputElement).checked)"
            />
            <div class="min-w-0 flex-1 space-y-1.5">
              <div class="flex flex-wrap items-center gap-1.5">
                <span class="text-sm font-medium text-[var(--ui-text)]">{{ item.name }}</span>
                <span class="rounded-full border border-[var(--ui-line)] px-1.5 py-0.5 text-[10px] text-[var(--ui-text-secondary)]">
                  {{ item.sourceLabel }}
                </span>
                <span class="rounded-full bg-[var(--ui-surface-raised)] px-1.5 py-0.5 text-[10px] text-[var(--ui-text-muted)]">
                  {{ transportLabel(item.transportKind) }}
                </span>
                <span
                  v-if="item.secretEnvKeys.length + item.secretHeaderKeys.length + (item.hasBearerToken ? 1 : 0) > 0"
                  class="inline-flex items-center gap-0.5 rounded-full bg-[var(--ui-accent-soft)] px-1.5 py-0.5 text-[10px] text-[var(--ui-accent)]"
                >
                  <Lock :size="10" />
                  {{ t("upstream.import.autoEncryptCount", { count: item.secretEnvKeys.length + item.secretHeaderKeys.length + (item.hasBearerToken ? 1 : 0) }) }}
                </span>
              </div>

              <p class="truncate font-mono text-[11px] text-[var(--ui-text-muted)]" :title="item.summaryTarget">
                {{ item.summaryTarget }}
              </p>
              <p v-if="item.sourcePath" class="font-mono text-[10px] text-[var(--ui-text-muted)]">
                {{ t("upstream.import.sourcePath", { path: item.sourcePath }) }}
              </p>

              <div
                v-if="item.blockedReason"
                class="flex items-center gap-1.5 text-xs text-[var(--ui-danger)]"
              >
                <AlertTriangle :size="12" class="shrink-0" />
                <span>{{ item.blockedReason }}</span>
              </div>

              <div
                v-else-if="selections[item.candidateId]?.selected"
                class="flex flex-wrap items-center gap-2 pt-1"
              >
                <label class="flex items-center gap-1.5 text-xs text-[var(--ui-text-secondary)]">
                  <span>{{ t("upstream.import.aliasLabel") }}</span>
                  <input
                    type="text"
                    :value="selections[item.candidateId]?.alias ?? item.suggestedAlias"
                    class="h-7 w-32 rounded-md border border-[var(--ui-line)] bg-[var(--ui-surface-raised)] px-2 font-mono text-xs text-[var(--ui-text)] outline-none focus:border-[var(--ui-accent)]"
                    @input="setSelectionField(item.candidateId, 'alias', ($event.target as HTMLInputElement).value)"
                  />
                </label>
                <select
                  :value="selections[item.candidateId]?.exposeMode ?? 'direct'"
                  class="h-7 rounded-md border border-[var(--ui-line)] bg-[var(--ui-surface-raised)] px-2 text-xs text-[var(--ui-text)] outline-none"
                  @change="setSelectionField(item.candidateId, 'exposeMode', ($event.target as HTMLSelectElement).value as UpstreamExposeMode)"
                >
                  <option value="direct">{{ t("upstream.import.modeDirectOption") }}</option>
                  <option value="proxy">{{ t("upstream.import.modeProxyOption") }}</option>
                </select>
                <span v-if="item.alreadyExistsAlias" class="text-[11px] text-[var(--ui-warning)]">
                  {{ t("upstream.import.aliasExistsHint") }}
                </span>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Aggregate & Replace (Harness Takeover) Option -->
      <div
        v-if="tab === 'scan' && candidates.length"
        class="space-y-3 rounded-[var(--ui-radius-control)] border p-3.5 transition"
        :class="
          replaceSourceConfigs
            ? 'border-[var(--ui-accent)]/45 bg-[var(--ui-accent-soft)]/25'
            : 'border-[var(--ui-line)] bg-[var(--ui-surface-subtle)]'
        "
      >
        <ToggleSwitch
          :model-value="replaceSourceConfigs"
          :disabled="importing"
          :label="t('upstream.import.replaceToggleLabel')"
          :description="t('upstream.import.replaceToggleDesc')"
          @update:model-value="emit('update:replaceSourceConfigs', $event)"
        />

        <template v-if="replaceSourceConfigs">
          <div class="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--ui-line)] pt-2.5">
            <span class="flex items-center gap-1.5 text-xs font-medium text-[var(--ui-text-secondary)]">
              <ArrowRightLeft :size="13" class="text-[var(--ui-accent)]" />
              {{ t("upstream.import.replaceConnectMode") }}
            </span>
            <SegmentedControl
              :items="CONNECT_MODE_ITEMS"
              :model-value="connectMode"
              :disabled="importing"
              :aria-label="t('upstream.import.replaceConnectModeAria')"
              @update:model-value="emit('update:connectMode', $event as TakeoverConnectMode)"
            />
          </div>

          <p v-if="loadingTakeoverPreview" class="text-xs text-[var(--ui-text-muted)]">
            {{ t("upstream.import.loadingPreview") }}
          </p>

          <div v-else-if="takeoverPreview.length" class="space-y-2">
            <div
              v-for="plan in takeoverPreview"
              :key="plan.sourceClient"
              class="rounded-md border border-[var(--ui-line)] bg-[var(--ui-surface-raised)] p-2.5 text-xs"
            >
              <div class="flex items-center justify-between gap-2">
                <div class="flex flex-wrap items-center gap-1.5">
                  <span class="font-semibold text-[var(--ui-text)]">{{ plan.sourceLabel }}</span>
                  <span class="font-mono text-[11px] text-[var(--ui-text-muted)]">{{ plan.displayPath }}</span>
                  <span class="rounded-full bg-[var(--ui-accent-soft)] px-1.5 py-0.5 text-[10px] font-medium text-[var(--ui-accent)]">
                    {{ plan.effectiveMode === 'http' ? t("upstream.import.effectiveHttp") : t("upstream.import.effectiveStdio") }}
                  </span>
                </div>
                <button
                  type="button"
                  class="flex items-center gap-0.5 text-[11px] text-[var(--ui-text-muted)] hover:text-[var(--ui-text)]"
                  @click="expandedPreviewKey = expandedPreviewKey === plan.sourceClient ? null : plan.sourceClient"
                >
                  <span>{{ t("upstream.import.configSnippet") }}</span>
                  <ChevronDown v-if="expandedPreviewKey === plan.sourceClient" :size="12" />
                  <ChevronRight v-else :size="12" />
                </button>
              </div>

              <div class="mt-1.5 space-y-0.5 font-mono text-[11px]">
                <div class="text-[var(--ui-danger)]">
                  {{ t("upstream.import.previewRemoved", { keys: plan.removedKeys.join(', ') }) }}
                </div>
                <div class="text-[var(--ui-success)]">
                  + {{ plan.alreadyHasCodingTools ? t("upstream.import.previewKeepExisting", { key: plan.injectedKey }) : t("upstream.import.previewWriteUnified", { key: plan.injectedKey }) }}
                </div>
              </div>

              <div
                v-if="plan.warning"
                class="mt-1.5 flex items-start gap-1.5 rounded bg-[var(--ui-warning-soft)] px-2 py-1 text-[11px] text-[var(--ui-warning)]"
              >
                <AlertTriangle :size="12" class="mt-0.5 shrink-0" />
                <span>{{ plan.warning }}</span>
              </div>

              <pre
                v-if="expandedPreviewKey === plan.sourceClient"
                class="mt-2 max-h-36 overflow-auto rounded bg-[var(--ui-surface-subtle)] p-2 font-mono text-[11px] text-[var(--ui-text-secondary)]"
              >{{ plan.entryPreview }}</pre>
            </div>
          </div>
        </template>
      </div>

      <div class="flex items-center justify-between gap-2 border-t border-[var(--ui-line)] pt-4">
        <span class="text-xs text-[var(--ui-text-muted)]">{{ t("upstream.import.selectedCount", { count: selectedCount }) }}</span>
        <div class="flex items-center gap-2">
          <BaseButton variant="secondary" :disabled="importing" @click="emit('close')">{{ t("common.cancel") }}</BaseButton>
          <BaseButton
            variant="primary"
            :disabled="selectedCount === 0 || hasBlockingPreviewWarning"
            :busy="importing"
            @click="emit('submit-import')"
          >
            {{ tab === 'scan' && replaceSourceConfigs ? t("upstream.import.submitReplace", { count: selectedCount }) : t("upstream.import.submitImport", { count: selectedCount }) }}
          </BaseButton>
        </div>
      </div>
    </div>
  </ModalDialog>
</template>
