<script setup lang="ts">
import { CheckCircle2, Pin, Plus, Sparkles } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import EmptyState from "$src/components/ui/EmptyState.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import StatusPill from "$src/components/ui/StatusPill.vue";
import { statusPresentation } from "$lib/ui-model";
import { t } from "$lib/i18n";
import type { DashboardAttentionItem, DashboardWorkspaceRow } from "$lib/dashboard-types";

defineProps<{
  showFocus: boolean;
  showWorkspaces: boolean;
  focused?: DashboardWorkspaceRow;
  attention: DashboardAttentionItem[];
  attentionTotal: number;
  healthState: string;
  healthLabel: string;
  healthDetail: string;
  spotlightWorkspaces: DashboardWorkspaceRow[];
  totalWorkspaces: number;
  pinnedIds: Set<string>;
  changedCount: (row: DashboardWorkspaceRow) => string | number;
}>();

const emit = defineEmits<{
  "open-path": [target: string | { path: string; query?: Record<string, string> }];
  "open-all-workspaces": [];
  "add-workspace": [];
}>();
</script>

<template>
  <div class="ui-bento-grid ui-bento-grid--compact">
    <GlassCard v-if="showFocus" variant="focal" class="flex flex-col justify-between">
      <div>
        <div class="ui-section-heading">
          <div class="inline-flex items-center gap-2">
            <span class="grid h-7 w-7 place-items-center rounded-full bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
              <Sparkles :size="14" />
            </span>
            <h2>{{ t("dashboard.focus.title") }}</h2>
          </div>
          <StatusPill
            v-if="focused"
            :status="
              focused.query.error || focused.query.stale
                ? 'unknown'
                : (focused.focus.plan?.status ?? focused.focus.goal?.status ?? focused.state?.execution.state ?? 'unknown')
            "
          />
        </div>

        <template v-if="focused">
          <div class="inline-flex items-center gap-2 rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-3 py-1 text-xs text-[var(--ui-text-secondary)]">
            <strong class="font-medium text-[var(--ui-text)]">{{ focused.workspace.name }}</strong>
            <span>·</span>
            <span>{{ statusPresentation(focused.state?.mode).label }}</span>
          </div>
          <h3 class="ui-focus-title">{{ focused.focus.title }}</h3>
          <p class="ui-secondary line-clamp-2 text-sm">{{ focused.focus.detail }}</p>
          <div v-if="focused.focus.step" class="ui-inset mt-4 px-3.5 py-2.5 text-xs text-[var(--ui-text-secondary)]">
            <span class="text-[var(--ui-text-muted)]">{{ t("dashboard.focus.activeStep") }}</span>
            <strong class="font-medium text-[var(--ui-text)]">{{ focused.focus.step.title }}</strong>
          </div>
        </template>
        <EmptyState
          v-else
          :title="t('dashboard.focus.emptyTitle')"
          :description="t('dashboard.focus.emptyDescription')"
        />
      </div>

      <div v-if="focused" class="mt-5 pt-2">
        <div class="flex items-center justify-between text-xs text-[var(--ui-text-muted)]">
          <span>{{ focused.focus.progress.label }}</span>
          <span class="font-mono font-medium text-[var(--ui-text-secondary)]">{{ focused.focus.progress.percent }}%</span>
        </div>
        <div class="ui-progress" :aria-label="focused.focus.progress.label">
          <span :style="{ width: focused.focus.progress.percent + '%' }" />
        </div>
        <div class="ui-actions mt-5">
          <BaseButton @click="emit('open-path', `/workspace/${focused.workspace.id}/planning`)">{{ t("dashboard.focus.viewTaskDetails") }}</BaseButton>
          <BaseButton variant="secondary" @click="emit('open-path', `/workspace/${focused.workspace.id}/changes`)">{{ t("dashboard.focus.reviewChanges") }}</BaseButton>
        </div>
      </div>
    </GlassCard>

    <GlassCard class="flex flex-col justify-between">
      <div>
        <div class="ui-section-heading">
          <div>
            <h2>{{ t("dashboard.attention.title") }}</h2>
            <p>{{ t("dashboard.attention.description") }}</p>
          </div>
          <span
            class="shrink-0 whitespace-nowrap rounded-full px-2.5 py-0.5 text-xs font-semibold tabular-nums"
            :class="
              attentionTotal > 0
                ? 'bg-[var(--ui-warning-soft)] text-[var(--ui-warning)]'
                : 'bg-[var(--ui-success-soft)] text-[var(--ui-success)]'
            "
          >
            {{ t("dashboard.attention.count", { n: attentionTotal }) }}
          </span>
        </div>

        <div class="space-y-1">
          <button
            v-if="healthState === 'warning' || healthState === 'error'"
            class="ui-list-action bg-[var(--ui-warning-soft)]/60"
            @click="emit('open-path', '/settings/connection?panel=health')"
          >
            <span>
              <strong>{{ t("dashboard.attention.globalConnection", { label: healthLabel }) }}</strong>
              <small>{{ healthDetail }}</small>
            </span>
            <span>{{ t("dashboard.attention.troubleshoot") }}</span>
          </button>

          <button
            v-for="item in attention"
            :key="item.key"
            class="ui-list-action !gap-2.5"
            @click="emit('open-path', { path: item.path, query: item.query })"
          >
            <span class="min-w-0">
              <strong class="truncate text-[13px]" :title="item.title">{{ item.title }}</strong>
              <small class="truncate">{{ item.detail }}</small>
            </span>
            <span class="shrink-0">{{ item.path.endsWith("/diagnostics") ? t("dashboard.attention.viewDiagnostics") : t("dashboard.attention.goToReview") }}</span>
          </button>
        </div>

        <div
          v-if="attentionTotal === 0"
          class="ui-inset flex items-center gap-3.5 p-4 text-sm text-[var(--ui-text-secondary)]"
        >
          <div class="grid h-9 w-9 shrink-0 place-items-center rounded-full bg-[var(--ui-success-soft)] text-[var(--ui-success)]">
            <CheckCircle2 :size="18" />
          </div>
          <div>
            <strong class="block text-sm font-semibold text-[var(--ui-text)]">{{ t("dashboard.attention.emptyTitle") }}</strong>
            <span class="mt-0.5 block text-xs text-[var(--ui-text-muted)]">{{ t("dashboard.attention.emptyDescription") }}</span>
          </div>
        </div>
      </div>
    </GlassCard>
  </div>

  <!-- Compact Spotlight of Top 6 Workspaces -->
  <GlassCard v-if="showWorkspaces">
    <div class="ui-section-heading">
      <div>
        <h2>{{ t("dashboard.spotlight.title") }}</h2>
        <p>{{ t("dashboard.spotlight.description", { n: spotlightWorkspaces.length }) }}</p>
      </div>
      <BaseButton v-if="totalWorkspaces > 6" variant="secondary" size="sm" @click="emit('open-all-workspaces')">
        {{ t("dashboard.spotlight.viewAll", { n: totalWorkspaces }) }}
      </BaseButton>
      <BaseButton v-else size="sm" @click="emit('add-workspace')">
        <Plus :size="14" /> {{ t("shell.nav.addWorkspace") }}
      </BaseButton>
    </div>

    <EmptyState v-if="!totalWorkspaces" :title="t('dashboard.workspaces.emptyTitle')" :description="t('dashboard.workspaces.emptyDescription')">
      <BaseButton @click="emit('add-workspace')">{{ t("dashboard.workspaces.addFirst") }}</BaseButton>
    </EmptyState>

    <div v-else class="grid gap-3 sm:grid-cols-2">
      <button
        v-for="row in spotlightWorkspaces"
        :key="row.workspace.id"
        type="button"
        class="ui-inset group flex flex-col justify-between p-3.5 text-left transition duration-150 hover:border-[var(--ui-line-strong)] hover:bg-[var(--ui-surface-hover)]"
        @click="emit('open-path', `/workspace/${row.workspace.id}`)"
      >
        <div class="flex items-start justify-between gap-2">
          <span class="inline-flex min-w-0 items-center gap-1.5">
            <Pin v-if="pinnedIds.has(row.workspace.id)" :size="12" class="shrink-0 text-[var(--ui-accent)]" />
            <strong class="truncate text-sm font-semibold text-[var(--ui-text)] group-hover:text-[var(--ui-accent)]">
              {{ row.workspace.name }}
            </strong>
          </span>
          <span class="shrink-0 font-mono text-[11px] text-[var(--ui-accent)]">{{ t("dashboard.workspaces.changedCount", { n: changedCount(row) }) }}</span>
        </div>
        <p class="mt-2 truncate text-xs text-[var(--ui-text-secondary)]">{{ row.focus.title }}</p>
      </button>
    </div>
  </GlassCard>
</template>
