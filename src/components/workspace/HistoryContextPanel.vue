<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { History, RefreshCw, Search } from "@lucide/vue";
import SaveBar from "../ui/SaveBar.vue";
import BaseButton from "../ui/BaseButton.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";
import { openUrl } from "$lib/api/app-info";
import { listHistorySessions, type HistorySessionSummary } from "$lib/api/history";
import { getPlanningState, type PlanningStateDto } from "$lib/api/planning";
import { createSessionReviewUrl, issueWorkspaceReviewUrl, listWorkspaceReviews, type WorkspaceReviewSummaryDto } from "$lib/api/workspaces";
import { t } from "$lib/i18n";
import { showToast } from "$lib/stores/toast";
import { statusPresentation } from "$lib/ui-model";
import { useUnsavedChanges } from "$lib/unsaved-changes";
import type { WorkspaceProfile } from "$lib/types";

const MAX_RECENT_TASKS = 20;
const MAX_OPERATION_REVIEWS_PER_SESSION = 3;

const props = defineProps<{
  showRecording?: boolean;
  workspaceId: string;
  profile: WorkspaceProfile;
  onSave: (recording: boolean, sessions: number[]) => Promise<void>;
}>();

const router = useRouter();
const loading = ref(false);
const saving = ref(false);
const sessions = ref<HistorySessionSummary[]>([]);
const reviews = ref<WorkspaceReviewSummaryDto[]>([]);
const planning = ref<PlanningStateDto | null>(null);
const reviewError = ref("");
const planningError = ref("");
const reviewBusy = ref(false);
const recording = ref(props.profile.runtime.history_recording ?? true);
const selected = ref<number[]>([...(props.profile.runtime.history_context_sessions ?? [])]);
const baselineRecording = ref(recording.value);
const baselineSelected = ref<number[]>([...selected.value].sort((a, b) => a - b));
const saveError = ref("");
const loadError = ref("");
const sessionSearch = ref("");
let loadGeneration = 0;

const sortedSessions = computed(() => [...sessions.value].sort((a, b) => b.number - a.number));
const recentTasks = computed(() =>
  [
    ...(planning.value?.plans ?? []).map((item) => ({ ...item, kind: t("workspace.historyPanel.kindPlan") })),
    ...(planning.value?.goals ?? []).map((item) => ({ ...item, kind: t("workspace.historyPanel.kindGoal") })),
  ]
    .sort((a, b) => (b.updated_at ?? "").localeCompare(a.updated_at ?? ""))
    .slice(0, MAX_RECENT_TASKS),
);

const filteredSessions = computed(() => {
  const q = sessionSearch.value.trim().toLowerCase();
  if (!q) return sortedSessions.value;
  return sortedSessions.value.filter(
    (s) =>
      String(s.number).includes(q) ||
      (s.title || "").toLowerCase().includes(q) ||
      (s.latest_focus || "").toLowerCase().includes(q) ||
      (s.path || "").toLowerCase().includes(q),
  );
});

const operationReviewsBySession = computed(() => {
  const bySession = new Map<string, WorkspaceReviewSummaryDto[]>();
  for (const review of reviews.value) {
    if (review.scope !== "operation" || !review.sessionId) continue;
    const list = bySession.get(review.sessionId);
    if (!list) {
      bySession.set(review.sessionId, [review]);
    } else if (list.length < MAX_OPERATION_REVIEWS_PER_SESSION) {
      list.push(review);
    }
  }
  return bySession;
});

const selectedSet = computed(() => new Set(selected.value));

const dirty = computed(() => {
  if (recording.value !== baselineRecording.value) return true;
  if (selected.value.length !== baselineSelected.value.length) return true;
  const sortedCurrent = [...selected.value].sort((a, b) => a - b);
  return sortedCurrent.some((num, idx) => num !== baselineSelected.value[idx]);
});

function syncBaseline() {
  baselineRecording.value = recording.value;
  baselineSelected.value = [...selected.value].sort((a, b) => a - b);
}

watch(
  () => [props.profile.runtime.history_recording, props.profile.runtime.history_context_sessions] as const,
  ([nextRecording, nextSessions]) => {
    if (dirty.value) return;
    recording.value = nextRecording ?? true;
    selected.value = [...(nextSessions ?? [])];
    syncBaseline();
  },
  { immediate: true },
);

async function viewSessionReview(session: HistorySessionSummary) {
  if (reviewBusy.value) return;
  if (!session.session_key) {
    showToast(t("workspace.historyPanel.missingSessionKey"), { kind: "error" });
    return;
  }
  reviewBusy.value = true;
  try {
    const review = await createSessionReviewUrl(props.workspaceId, session.session_key);
    if (!review) {
      showToast(t("workspace.historyPanel.noAiChanges"), { kind: "success" });
      return;
    }
    await openUrl(review.url);
    reviews.value = await listWorkspaceReviews(props.workspaceId);
  } catch (error) {
    showToast(String(error), { title: t("workspace.historyPanel.diffErrorTitle"), kind: "error" });
  } finally {
    reviewBusy.value = false;
  }
}

async function viewReview(id: string) {
  if (reviewBusy.value) return;
  reviewBusy.value = true;
  try {
    const url = await issueWorkspaceReviewUrl(props.workspaceId, id);
    await openUrl(url);
  } catch (error) {
    showToast(String(error), { title: t("workspace.historyPanel.reviewErrorTitle"), kind: "error" });
  } finally {
    reviewBusy.value = false;
  }
}

async function load(clearExisting = false) {
  const workspaceId = props.workspaceId;
  const generation = ++loadGeneration;
  loading.value = true;
  loadError.value = "";
  reviewError.value = "";
  planningError.value = "";
  if (clearExisting) {
    sessions.value = [];
    reviews.value = [];
    planning.value = null;
  }
  const [history, changeReviews, taskState] = await Promise.allSettled([
    listHistorySessions(workspaceId),
    listWorkspaceReviews(workspaceId),
    getPlanningState(workspaceId),
  ]);
  if (generation !== loadGeneration || props.workspaceId !== workspaceId) return;
  if (history.status === "fulfilled") sessions.value = history.value.sessions ?? [];
  else loadError.value = String(history.reason);
  if (changeReviews.status === "fulfilled") reviews.value = changeReviews.value;
  else reviewError.value = t("workspace.historyPanel.reviewUnavailable");
  if (taskState.status === "fulfilled") planning.value = taskState.value;
  else planningError.value = t("workspace.historyPanel.planningUnavailable", { error: String(taskState.reason) });
  loading.value = false;
}

function openTask(id: string) {
  void router.push({ path: "/workspace/" + props.workspaceId + "/planning", query: { item: id } });
}

function toggle(number: number, checked: boolean) {
  selected.value = checked
    ? [...new Set([...selected.value, number])]
    : selected.value.filter((item) => item !== number);
}

async function save() {
  if (saving.value) return false;
  if (!dirty.value) return true;
  saving.value = true;
  saveError.value = "";
  try {
    await props.onSave(recording.value, [...selected.value]);
    syncBaseline();
    showToast(t("workspace.historyPanel.savedToast"), { kind: "success" });
    return true;
  } catch (error) {
    saveError.value = String(error);
    return false;
  } finally {
    saving.value = false;
  }
}

useUnsavedChanges(() => t("workspace.historyPanel.unsavedLabel"), dirty, save);
onMounted(() => {
  void load(false);
});
watch(
  () => props.workspaceId,
  () => {
    void load(true);
  },
);
onBeforeUnmount(() => {
  loadGeneration += 1;
});
</script>

<template>
  <div class="grid gap-4">
    <ToggleSwitch
      v-if="showRecording !== false"
      v-model="recording"
      :disabled="saving"
      :label="t('workspace.historyPanel.recordLabel')"
      :description="t('workspace.historyPanel.recordDesc')"
    />
    <p v-if="loadError" class="ui-danger" role="alert">
      {{ t("workspace.historyPanel.loadError", { error: loadError }) }}
      <BaseButton variant="secondary" size="sm" @click="load()">{{ t("common.retry") }}</BaseButton>
    </p>
    <div>
      <div class="mb-2 flex items-center justify-between">
        <div>
          <p class="text-xs font-semibold">{{ t("workspace.historyPanel.injectTitle") }}</p>
          <p class="mt-0.5 text-xs text-[var(--ui-text-muted)]">{{ t("workspace.historyPanel.injectDesc") }}</p>
        </div>
        <BaseButton variant="ghost" size="sm" :disabled="loading" @click="load()">
          <RefreshCw :size="14" :class="{ 'animate-spin': loading }" /> {{ t("common.refresh") }}
        </BaseButton>
      </div>

      <p v-if="reviewError" class="ui-muted mb-2" role="status">{{ reviewError }}</p>
      <div class="max-h-[380px] space-y-2 overflow-y-auto rounded-2xl bg-[var(--ui-surface-subtle)] p-2.5">
        <!-- Sticky Search Bar (zero backdrop-filter inside scroll area) -->
        <div class="sticky top-0 z-10 bg-[var(--ui-surface-subtle)] pb-1.5 pt-0.5">
          <div class="relative">
            <Search :size="13" class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-[var(--ui-text-muted)]" />
            <input
              v-model="sessionSearch"
              type="text"
              :placeholder="t('workspace.historyPanel.searchPlaceholder')"
              class="h-8 w-full rounded-xl border border-[var(--ui-line)] bg-[var(--ui-surface-raised)] pl-7 pr-3 text-xs text-[var(--ui-text)] outline-none transition focus:border-[var(--ui-accent)]"
            />
          </div>
        </div>

        <div
          v-for="session in filteredSessions"
          :key="session.number"
          class="flex gap-3 rounded-xl border border-[var(--ui-line)]/50 bg-[var(--ui-surface)]/60 p-2.5 transition hover:bg-[var(--ui-surface-hover)]"
        >
          <input
            :aria-label="t('workspace.historyPanel.injectAria', { number: session.number, title: session.title })"
            type="checkbox"
            :disabled="saving"
            class="mt-1 shrink-0 accent-[var(--ui-accent)]"
            :checked="selectedSet.has(session.number)"
            @change="toggle(session.number, ($event.target as HTMLInputElement).checked)"
          />
          <span class="min-w-0 flex-1">
            <div class="flex items-center gap-2">
              <span class="rounded bg-[var(--ui-accent-soft)] px-1.5 py-0.5 text-[10px] font-semibold text-[var(--ui-accent)]">
                #{{ session.number }}
              </span>
              <span class="block truncate text-xs font-semibold text-[var(--ui-text)]">{{ session.title || t("workspace.historyPanel.defaultSessionTitle") }}</span>
            </div>
            <span class="mt-1 block line-clamp-2 text-xs leading-4 text-[var(--ui-text-muted)]">{{ session.latest_focus || session.path }}</span>
            <span class="mt-2 flex flex-wrap gap-1.5">
              <BaseButton v-if="session.session_key" variant="secondary" size="sm" @click.prevent="viewSessionReview(session)">
                {{ t("workspace.historyPanel.viewSessionDiff") }}
              </BaseButton>
              <BaseButton
                v-for="review in (session.session_key ? operationReviewsBySession.get(session.session_key) ?? [] : [])"
                :key="review.id"
                variant="ghost"
                size="sm"
                @click.prevent="viewReview(review.id)"
              >
                {{ t("workspace.historyPanel.viewOperationSnapshot") }}
              </BaseButton>
            </span>
            <details class="ui-disclosure mt-2">
              <summary class="cursor-pointer text-xs text-[var(--ui-text-muted)]">{{ t("workspace.historyPanel.viewSummary") }}</summary>
              <div class="ui-disclosure-body text-xs">
                <p class="ui-muted">{{ t("workspace.historyPanel.entryCount", { n: session.entry_count, time: session.created_at ?? "" }) }}</p>
                <p v-for="snippet in session.snippets" :key="snippet.turn_id" class="whitespace-pre-wrap break-words text-[11px]">
                  {{ snippet.text }}
                </p>
                <p v-if="!session.snippets.length" class="text-[11px]">{{ t("workspace.historyPanel.noSnippets") }}</p>
              </div>
            </details>
          </span>
        </div>

        <div v-if="loading" class="px-4 py-6 text-center text-xs text-[var(--ui-text-muted)]">{{ t("workspace.historyPanel.loadingArchive") }}</div>
        <div v-else-if="!loadError && !filteredSessions.length" class="px-4 py-6 text-center">
          <p class="text-xs font-medium text-[var(--ui-text-secondary)]">{{ sessionSearch ? t("workspace.historyPanel.emptySearchTitle") : t("workspace.historyPanel.emptyTitle") }}</p>
          <p class="mt-1 text-xs leading-5 text-[var(--ui-text-muted)]">
            {{
              sessionSearch
                ? t("workspace.historyPanel.emptySearchDesc")
                : t("workspace.historyPanel.emptyDesc")
            }}
          </p>
        </div>
      </div>
    </div>

    <p v-if="planningError" class="ui-muted" role="status">{{ planningError }}</p>
    <div v-if="recentTasks.length" class="min-w-0">
      <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
        <div>
          <p class="text-xs font-semibold">{{ t("workspace.historyPanel.taskHistoryTitle") }}</p>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("workspace.historyPanel.taskHistoryDesc") }}</p>
        </div>
        <History :size="16" class="text-[var(--ui-text-muted)]" />
      </div>
      <div class="max-h-72 space-y-1 overflow-y-auto rounded-xl border border-[var(--ui-line)] p-2">
        <button
          v-for="task in recentTasks"
          :key="task.id"
          type="button"
          class="flex w-full min-w-0 items-center gap-2 rounded-lg px-3 py-2 text-left hover:bg-[var(--ui-surface-hover)]"
          @click="openTask(task.id)"
        >
          <span class="shrink-0 text-[10px] text-[var(--ui-text-muted)]">{{ task.kind }}</span>
          <span class="min-w-0 flex-1 truncate text-xs font-medium">{{ task.title }}</span>
          <span class="shrink-0 text-[10px] text-[var(--ui-text-muted)]">{{ statusPresentation(task.status).label }}</span>
        </button>
      </div>
    </div>

    <SaveBar :dirty="dirty" :busy="saving" :error="saveError" :label="t('workspace.historyPanel.saveLabel')" @save="save" />
  </div>
</template>
