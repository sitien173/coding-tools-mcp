<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { ChevronDown, ExternalLink, RefreshCw, Search, Trash2 } from "@lucide/vue";
import GlassCard from "../ui/GlassCard.vue";
import BaseButton from "../ui/BaseButton.vue";
import EmptyState from "../ui/EmptyState.vue";
import ConfirmDialog from "../ui/ConfirmDialog.vue";
import SelectField from "../ui/SelectField.vue";
import { getCachedWorkspaceReviews, peekCachedWorkspaceReviews, setCachedWorkspaceReviews } from "$lib/workspace-status-cache";
import {
  createSessionReviewUrl,
  createWorkspaceReviewUrl,
  deleteWorkspaceReview,
  issueWorkspaceReviewUrl,
  type WorkspaceReviewSummaryDto,
} from "$lib/api/workspaces";
import { listHistorySessions, type HistorySessionSummary } from "$lib/api/history";
import { openUrl } from "$lib/api/app-info";
import { formatShortDateTime } from "$lib/formatters";
import { t } from "$lib/i18n";
import { showToast } from "$lib/stores/toast";

const props = defineProps<{
  workspaceId: string;
}>();

const reviews = computed(() => peekCachedWorkspaceReviews(props.workspaceId) ?? []);
const sessions = ref<HistorySessionSummary[]>([]);
const selectedSession = ref("");
const filter = ref("all");
const searchQuery = ref("");
const busy = ref(false);
const error = ref("");
const pending = ref<WorkspaceReviewSummaryDto | null>(null);
const activeMenuId = ref<string | null>(null);
let disposed = false;

const sortedReviews = computed(() => [...reviews.value].sort((a, b) => b.createdAt - a.createdAt));

const filtered = computed(() =>
  sortedReviews.value.filter((r) => {
    const matchesScope = filter.value === "all" || r.scope === filter.value;
    const q = searchQuery.value.trim().toLowerCase();
    const matchesQuery = !q || (r.summary || "").toLowerCase().includes(q) || (r.sessionId || "").toLowerCase().includes(q);
    return matchesScope && matchesQuery;
  }),
);

const sessionOptions = computed(() => [
  { value: "", label: t("workspace.changes.selectSession") },
  ...sessions.value.filter((s) => s.session_key).map((s) => ({ value: s.session_key!, label: `#${s.number} ${s.title || t("workspace.historyPanel.defaultSessionTitle")}` })),
]);

async function load() {
  error.value = "";
  try {
    const [_, history] = await Promise.all([getCachedWorkspaceReviews(props.workspaceId, true), listHistorySessions(props.workspaceId)]);
    if (!disposed) sessions.value = history.sessions;
  } catch (e) {
    if (!disposed) error.value = String(e);
  }
}

async function generate(scope: "workspace" | "session") {
  if (busy.value) return;
  busy.value = true;
  error.value = "";
  try {
    const review = scope === "workspace" ? await createWorkspaceReviewUrl(props.workspaceId) : await createSessionReviewUrl(props.workspaceId, selectedSession.value);
    if (review) {
      await openUrl(review.url);
      await load();
    } else {
      showToast(t("workspace.changes.noChangesToast"), { kind: "info" });
    }
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}

async function view(id: string) {
  try {
    await openUrl(await issueWorkspaceReviewUrl(props.workspaceId, id));
  } catch (e) {
    error.value = String(e);
  }
}

async function remove() {
  if (!pending.value || busy.value) return;
  busy.value = true;
  try {
    await deleteWorkspaceReview(props.workspaceId, pending.value.id);
    setCachedWorkspaceReviews(
      props.workspaceId,
      reviews.value.filter((r) => r.id !== pending.value!.id),
    );
    pending.value = null;
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
  }
}

function date(value: number) {
  return formatShortDateTime(value * 1000);
}

function handleGlobalClick(e: MouseEvent) {
  const target = e.target as HTMLElement;
  if (!target.closest(".ui-row-menu-container")) {
    activeMenuId.value = null;
  }
}

onMounted(() => {
  void load();
  window.addEventListener("click", handleGlobalClick);
});

onUnmounted(() => {
  disposed = true;
  window.removeEventListener("click", handleGlobalClick);
});
</script>

<template>
  <div class="ui-stack">
    <GlassCard variant="focal">
      <div class="ui-section-heading flex-wrap">
        <div>
          <h2>{{ t("workspace.changes.snapshotTitle") }}</h2>
          <p>{{ t("workspace.changes.snapshotDesc") }}</p>
        </div>
        <BaseButton :busy="busy" @click="generate('workspace')">
          <ExternalLink v-if="!busy" :size="14" /> {{ t("workspace.changes.viewWorkspaceDiff") }}
        </BaseButton>
      </div>

      <div class="ui-inset p-4">
        <div class="ui-form-row">
          <SelectField v-model="selectedSession" :label="t('workspace.changes.aggregateBySession')" :options="sessionOptions" />
          <BaseButton variant="secondary" :disabled="!selectedSession" :busy="busy" @click="generate('session')">{{ t("workspace.changes.generateSessionDiff") }}</BaseButton>
        </div>
        <p class="ui-muted mt-2.5">{{ t("workspace.changes.diffScopeNote") }}</p>
      </div>
    </GlassCard>

    <GlassCard class="relative">
      <div class="ui-section-heading">
        <div class="flex items-center gap-2.5">
          <h2>{{ t("workspace.changes.historySnapshotsTitle") }}</h2>
          <span class="rounded-full bg-[var(--ui-surface-subtle)] px-2.5 py-0.5 font-mono text-xs text-[var(--ui-text-muted)]">
            {{ sortedReviews.length }}
          </span>
        </div>
        <BaseButton variant="ghost" size="sm" @click="load">
          <RefreshCw :size="13" /> {{ t("common.refresh") }}
        </BaseButton>
      </div>

      <div class="ui-inset mb-4 flex flex-wrap items-center gap-3 p-3">
        <div class="w-40 shrink-0">
          <SelectField
            v-model="filter"
            :options="[
              { value: 'all', label: t('workspace.changes.scopeAll') },
              { value: 'workspace', label: t('workspace.changes.scopeWorkspace') },
              { value: 'session', label: t('workspace.changes.scopeSession') },
              { value: 'operation', label: t('workspace.changes.scopeOperation') },
            ]"
          />
        </div>
        <div class="relative min-w-[200px] flex-1">
          <Search :size="14" class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-[var(--ui-text-muted)]" />
          <input
            v-model="searchQuery"
            type="text"
            :placeholder="t('workspace.changes.searchPlaceholder')"
            class="h-10 w-full rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface-raised)] pl-9 pr-4 text-xs text-[var(--ui-text)] outline-none transition focus:border-[var(--ui-accent)] focus:shadow-[var(--focus-ring)]"
          />
        </div>
      </div>

      <p v-if="error" class="ui-danger mb-4 text-xs" role="alert">{{ error }}</p>

      <div class="max-h-[560px] space-y-2 overflow-y-auto">
        <div
          v-for="review in filtered"
          :key="review.id"
          class="ui-inset flex flex-wrap items-center justify-between gap-3 px-4 py-3.5 transition hover:border-[var(--ui-line-strong)] hover:bg-[var(--ui-surface-hover)]"
        >
          <div class="min-w-0 flex-1 space-y-1.5">
            <div class="flex flex-wrap items-center gap-2">
              <span
                :class="
                  review.scope === 'operation'
                    ? 'bg-purple-500/12 text-purple-600 dark:text-purple-400'
                    : review.scope === 'session'
                      ? 'bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]'
                      : 'bg-[var(--ui-success-soft)] text-[var(--ui-success)]'
                "
                class="rounded-full px-2.5 py-0.5 text-[10.5px] font-semibold"
              >
                {{ review.scope === "operation" ? t("workspace.changes.badgeOperation") : review.scope === "session" ? t("workspace.changes.badgeSession") : t("workspace.changes.badgeWorkspace") }}
              </span>
              <strong class="truncate text-sm font-semibold text-[var(--ui-text)]">{{ review.summary || t("workspace.changes.defaultSummary") }}</strong>
            </div>

            <div class="flex flex-wrap items-center gap-x-2.5 gap-y-1 text-xs text-[var(--ui-text-muted)]">
              <span class="tabular-nums">{{ t("workspace.changes.fileCount", { n: review.files }) }}</span>
              <span>·</span>
              <span class="rounded-full bg-[var(--ui-success-soft)] px-2 py-0.5 font-mono font-medium text-[var(--ui-success)]">+{{ review.additions }}</span>
              <span class="rounded-full bg-[var(--ui-danger-soft)] px-2 py-0.5 font-mono font-medium text-[var(--ui-danger)]">−{{ review.deletions }}</span>
              <span>·</span>
              <span class="font-mono text-[11px]">{{ date(review.createdAt) }}</span>
              <template v-if="review.sessionId">
                <span>·</span>
                <span class="max-w-[200px] truncate font-mono text-[11px]" :title="review.sessionId">{{ t("workspace.changes.sessionLabel", { id: review.sessionId }) }}</span>
              </template>
            </div>
          </div>

          <div class="flex shrink-0 items-center gap-2">
            <BaseButton variant="secondary" size="sm" @click="view(review.id)">{{ t("workspace.changes.openDiff") }}</BaseButton>
            <div class="ui-row-menu-container relative">
              <BaseButton
                variant="ghost"
                size="sm"
                class="gap-1 text-[var(--ui-text-secondary)]"
                @click.stop="activeMenuId = activeMenuId === review.id ? null : review.id"
              >
                {{ t("workspace.changes.manage") }}
                <ChevronDown :size="12" class="transition-transform duration-150" :class="{ 'rotate-180': activeMenuId === review.id }" />
              </BaseButton>
              <div v-if="activeMenuId === review.id" class="ui-menu right-0 top-[calc(100%+6px)] min-w-[132px]">
                <BaseButton variant="danger" size="sm" class="w-full justify-start text-xs" @click="pending = review; activeMenuId = null">
                  <Trash2 :size="13" /> {{ t("workspace.changes.deleteSnapshot") }}
                </BaseButton>
              </div>
            </div>
          </div>
        </div>
      </div>

      <EmptyState
        v-if="!filtered.length && !error"
        :title="searchQuery ? t('workspace.changes.emptySearchTitle') : t('workspace.changes.emptyTitle')"
        :description="searchQuery ? t('workspace.changes.emptySearchDesc') : t('workspace.changes.emptyDesc')"
      />
    </GlassCard>

    <ConfirmDialog
      :open="!!pending"
      :title="t('workspace.changes.deleteDialogTitle')"
      :message="t('workspace.changes.deleteDialogMessage')"
      severity="danger"
      :busy="busy"
      :confirm-text="t('workspace.changes.deleteDialogConfirm')"
      @confirm="remove"
      @cancel="pending = null"
    />
  </div>
</template>
