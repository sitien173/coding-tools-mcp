<script setup lang="ts">
import { Activity, AlertCircle, CheckCircle2, Clock3, HardDrive, Layers, Settings2, Trash2 } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import ModalDialog from "$src/components/ui/ModalDialog.vue";

defineProps<{
  total: number;
  errorCount: number;
  workspaceCount: number;
  pageNumber: number;
  pageCount: number;
  successRate: number | null;
  selectedWorkspaceName: string;
  workspaceId: string;
  retentionDays: number;
  retentionPresets: readonly number[];
  savingRetention: boolean;
}>();

const retentionModalOpen = defineModel<boolean>("retentionModalOpen", { required: true });
const retentionInput = defineModel<number>("retentionInput", { required: true });

const emit = defineEmits<{
  "open-retention": [];
  "save-retention": [];
  "clear-records": [scope: "workspace" | "all"];
}>();
</script>

<template>
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
    <GlassCard :padded="false" class="p-4">
      <div class="flex items-center justify-between">
        <span class="text-xs font-medium text-[var(--ui-text-muted)]">Matching Calls</span>
        <div class="grid h-8 w-8 place-items-center rounded-full bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
          <Activity :size="15" />
        </div>
      </div>
      <div class="mt-3 flex items-baseline gap-2">
        <span class="font-mono text-2xl font-bold tracking-tight tabular-nums text-[var(--ui-text)]">
          {{ total.toLocaleString() }}
        </span>
        <span class="text-xs text-[var(--ui-text-muted)]">{{ total === 0 ? 'No calls' : 'calls' }}</span>
      </div>
      <div class="mt-2 flex items-center justify-between text-xs text-[var(--ui-text-muted)]">
        <span>Current page</span>
        <span class="font-mono font-medium text-[var(--ui-text-secondary)]">{{ total === 0 ? "—" : `${pageNumber} / ${pageCount}` }}</span>
      </div>
    </GlassCard>

    <GlassCard :padded="false" class="p-4">
      <div class="flex items-center justify-between">
        <span class="text-xs font-medium text-[var(--ui-text-muted)]">Success Rate</span>
        <div
          class="grid h-8 w-8 place-items-center rounded-full"
          :class="
            total === 0
              ? 'bg-[var(--ui-surface-subtle)] text-[var(--ui-text-muted)]'
              : errorCount === 0
                ? 'bg-[var(--ui-success-soft)] text-[var(--ui-success)]'
                : 'bg-[var(--ui-warning-soft)] text-[var(--ui-warning)]'
          "
        >
          <Activity v-if="total === 0" :size="15" />
          <CheckCircle2 v-else-if="errorCount === 0" :size="15" />
          <AlertCircle v-else :size="15" />
        </div>
      </div>
      <div class="mt-3 flex items-baseline gap-2">
        <span
          class="font-mono text-2xl font-bold tracking-tight tabular-nums"
          :class="successRate === null ? 'text-[var(--ui-text-muted)]' : errorCount === 0 ? 'text-[var(--ui-success)]' : 'text-[var(--ui-warning)]'"
        >
          {{ successRate === null ? "—" : `${successRate}%` }}
        </span>
        <span class="text-xs text-[var(--ui-text-muted)]">
          {{ successRate === null ? 'No data' : errorCount > 0 ? `${errorCount} failed` : 'All passed' }}
        </span>
      </div>
      <div v-if="successRate !== null" class="mt-2.5 h-1.5 w-full overflow-hidden rounded-full bg-[var(--ui-line)]">
        <div
          class="h-full rounded-full transition-[width] duration-500 ease-out"
          :class="successRate >= 95 ? 'bg-[var(--ui-success)]' : successRate >= 80 ? 'bg-[var(--ui-warning)]' : 'bg-[var(--ui-danger)]'"
          :style="{ width: `${successRate}%` }"
        />
      </div>
    </GlassCard>

    <GlassCard :padded="false" class="p-4">
      <div class="flex items-center justify-between">
        <span class="text-xs font-medium text-[var(--ui-text-muted)]">Workspaces</span>
        <div class="grid h-8 w-8 place-items-center rounded-full bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
          <Layers :size="15" />
        </div>
      </div>
      <div class="mt-3 flex items-baseline gap-2">
        <span class="font-mono text-2xl font-bold tracking-tight tabular-nums text-[var(--ui-text)]">
          {{ workspaceCount }}
        </span>
        <span class="text-xs text-[var(--ui-text-muted)]">active workspaces</span>
      </div>
      <p class="mt-2 truncate text-xs text-[var(--ui-text-muted)]" :title="selectedWorkspaceName">
        {{ 'Scope: ' }}<span class="font-medium text-[var(--ui-text-secondary)]">{{ selectedWorkspaceName }}</span>
      </p>
    </GlassCard>

    <GlassCard :padded="false" class="p-4">
      <div class="flex items-center justify-between">
        <span class="text-xs font-medium text-[var(--ui-text-muted)]">Log Retention</span>
        <div class="grid h-8 w-8 place-items-center rounded-full bg-[var(--ui-surface-subtle)] text-[var(--ui-text-secondary)]">
          <HardDrive :size="15" />
        </div>
      </div>
      <div class="mt-3 flex items-center justify-between">
        <div class="flex items-baseline gap-1.5">
          <span class="font-mono text-2xl font-bold tracking-tight tabular-nums text-[var(--ui-text)]">
            {{ retentionDays }}
          </span>
          <span class="text-xs text-[var(--ui-text-muted)]">days (auto-rotate)</span>
        </div>
        <button
          type="button"
          class="inline-flex items-center gap-1 rounded-full bg-[var(--ui-accent-soft)] px-2.5 py-1 text-xs font-medium text-[var(--ui-accent)] transition hover:brightness-95"
          @click="emit('open-retention')"
        >
          <Settings2 :size="12" /> Adjust
        </button>
      </div>
      <p class="mt-2 text-xs text-[var(--ui-text-muted)]">Stored only in local data directory</p>
    </GlassCard>
  </div>

  <details class="ui-disclosure">
    <summary>{{ 'Audit Cleanup & Retention Policy' }} <span class="ui-muted">Clears local audit logs only; source code is unaffected</span></summary>
    <div class="ui-disclosure-body">
      <div class="ui-actions">
        <BaseButton variant="secondary" size="sm" @click="emit('open-retention')">
          <Clock3 :size="13" /> {{ `Change Retention (${retentionDays} days)` }}
        </BaseButton>
        <BaseButton v-if="workspaceId" variant="secondary" size="sm" @click="emit('clear-records', 'workspace')">
          <Trash2 :size="13" /> Clear Filtered Workspace Logs
        </BaseButton>
        <BaseButton variant="danger" size="sm" @click="emit('clear-records', 'all')">
          <Trash2 :size="13" /> Clear All Audit Records
        </BaseButton>
      </div>
    </div>
  </details>

  <ModalDialog
    :open="retentionModalOpen"
    title="Configure Audit Log Retention"
    description="Tool call records older than the retention period are automatically and safely pruned on startup or periodic rotation."
    @close="retentionModalOpen = false"
  >
    <div class="space-y-4">
      <div>
        <label class="mb-2 block text-xs font-semibold text-[var(--ui-text)]">Quick Presets</label>
        <div class="grid grid-cols-3 gap-2.5">
          <button
            v-for="days in retentionPresets"
            :key="days"
            type="button"
            class="rounded-[var(--ui-radius-inset)] border px-3 py-2.5 text-center transition-colors"
            :class="
              retentionInput === days
                ? 'border-[var(--ui-accent)] bg-[var(--ui-accent-soft)] font-semibold text-[var(--ui-accent)]'
                : 'border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] text-xs text-[var(--ui-text-secondary)] hover:bg-[var(--ui-surface-hover)]'
            "
            @click="retentionInput = days"
          >
            <span class="block font-mono text-sm font-semibold">{{ `${days} days` }}</span>
            <span class="mt-0.5 block text-[11px] text-[var(--ui-text-muted)]">
              {{ days === 30 ? 'Recommended' : days === 365 ? 'Long-term' : `${Math.round(days / 7)} weeks` }}
            </span>
          </button>
        </div>
      </div>

      <div class="ui-inset p-4">
        <label class="mb-1.5 block text-xs font-medium text-[var(--ui-text-secondary)]">Custom Retention Days (1–365)</label>
        <div class="flex items-center gap-2">
          <input
            v-model.number="retentionInput"
            type="number"
            min="1"
            max="365"
            class="h-9 w-28 rounded-[var(--ui-radius-control)] border border-[var(--ui-line)] bg-[var(--ui-surface-raised)] px-3 font-mono text-sm font-semibold text-[var(--ui-text)] outline-none focus:border-[var(--ui-accent)]"
          />
          <span class="text-xs text-[var(--ui-text-muted)]">days</span>
        </div>
      </div>

      <div class="flex items-center justify-end gap-2 pt-2">
        <BaseButton variant="ghost" size="sm" @click="retentionModalOpen = false">Cancel</BaseButton>
        <BaseButton variant="primary" size="sm" :busy="savingRetention" @click="emit('save-retention')">Save Retention Policy</BaseButton>
      </div>
    </div>
  </ModalDialog>
</template>
