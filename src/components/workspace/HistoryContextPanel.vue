<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { RefreshCw, Search } from "@lucide/vue";
import SaveBar from "../ui/SaveBar.vue";
import BaseButton from "../ui/BaseButton.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";
import { openUrl } from "$lib/api/app-info";
import { listHistorySessions, type HistorySessionSummary } from "$lib/api/history";
import { createSessionReviewUrl, issueWorkspaceReviewUrl, listWorkspaceReviews, type WorkspaceReviewSummaryDto } from "$lib/api/workspaces";
import { showToast } from "$lib/stores/toast";
import { useUnsavedChanges } from "$lib/unsaved-changes";
import type { WorkspaceProfile } from "$lib/types";

const MAX_OPERATION_REVIEWS_PER_SESSION = 3;

const props = defineProps<{
  showRecording?: boolean;
  workspaceId: string;
  profile: WorkspaceProfile;
  onSave: (recording: boolean, sessions: number[]) => Promise<void>;
}>();

const loading = ref(false);
const saving = ref(false);
const sessions = ref<HistorySessionSummary[]>([]);
const reviews = ref<WorkspaceReviewSummaryDto[]>([]);
const reviewError = ref("");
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
    showToast("This history session has no session key for aggregating a Review", { kind: "error" });
    return;
  }
  reviewBusy.value = true;
  try {
    const review = await createSessionReviewUrl(props.workspaceId, session.session_key);
    if (!review) {
      showToast("No aggregatable AI changes in this session yet", { kind: "success" });
      return;
    }
    await openUrl(review.url);
    reviews.value = await listWorkspaceReviews(props.workspaceId);
  } catch (error) {
    showToast(String(error), { title: "Unable to generate session diff", kind: "error" });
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
    showToast(String(error), { title: "Unable to open Review", kind: "error" });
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
  if (clearExisting) {
    sessions.value = [];
    reviews.value = [];
  }
  const [history, changeReviews] = await Promise.allSettled([
    listHistorySessions(workspaceId),
    listWorkspaceReviews(workspaceId),
  ]);
  if (generation !== loadGeneration || props.workspaceId !== workspaceId) return;
  if (history.status === "fulfilled") sessions.value = history.value.sessions ?? [];
  else loadError.value = String(history.reason);
  if (changeReviews.status === "fulfilled") reviews.value = changeReviews.value;
  else reviewError.value = "Change snapshots are temporarily unavailable; history browsing is unaffected.";
  loading.value = false;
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
    showToast("History context settings saved", { kind: "success" });
    return true;
  } catch (error) {
    saveError.value = String(error);
    return false;
  } finally {
    saving.value = false;
  }
}

useUnsavedChanges(() => "History Context", dirty, save);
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
      label="Record History Session"
      description="Write development history to docs/history-session inside the project for cross-session recovery."
    />
    <p v-if="loadError" class="ui-danger" role="alert">
      {{ `Failed to load history: ${loadError}` }}
      <BaseButton variant="secondary" size="sm" @click="load()">Retry</BaseButton>
    </p>
    <div>
      <div class="mb-2 flex items-center justify-between">
        <div>
          <p class="text-xs font-semibold">History Sessions Injected into Current Context</p>
          <p class="mt-0.5 text-xs text-[var(--ui-text-muted)]">Select only sessions that genuinely need long-term carry-over to avoid context bloat. Newest sessions appear first.</p>
        </div>
        <BaseButton variant="ghost" size="sm" :disabled="loading" @click="load()">
          <RefreshCw :size="14" :class="{ 'animate-spin': loading }" /> Refresh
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
              placeholder="Search session title or number…"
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
            :aria-label="`Inject session ${session.number} ${session.title}`"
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
              <span class="block truncate text-xs font-semibold text-[var(--ui-text)]">{{ session.title || 'Dev Session' }}</span>
            </div>
            <span class="mt-1 block line-clamp-2 text-xs leading-4 text-[var(--ui-text-muted)]">{{ session.latest_focus || session.path }}</span>
            <span class="mt-2 flex flex-wrap gap-1.5">
              <BaseButton v-if="session.session_key" variant="secondary" size="sm" @click.prevent="viewSessionReview(session)">
                View Session Diff
              </BaseButton>
              <BaseButton
                v-for="review in (session.session_key ? operationReviewsBySession.get(session.session_key) ?? [] : [])"
                :key="review.id"
                variant="ghost"
                size="sm"
                @click.prevent="viewReview(review.id)"
              >
                View Operation Snapshot
              </BaseButton>
            </span>
            <details class="ui-disclosure mt-2">
              <summary class="cursor-pointer text-xs text-[var(--ui-text-muted)]">View Session Summary</summary>
              <div class="ui-disclosure-body text-xs">
                <p class="ui-muted">{{ `${session.entry_count} entries · ${session.created_at ?? ""}` }}</p>
                <p v-for="snippet in session.snippets" :key="snippet.turn_id" class="whitespace-pre-wrap break-words text-[11px]">
                  {{ snippet.text }}
                </p>
                <p v-if="!session.snippets.length" class="text-[11px]">No summary snippets yet.</p>
              </div>
            </details>
          </span>
        </div>

        <div v-if="loading" class="px-4 py-6 text-center text-xs text-[var(--ui-text-muted)]">Loading history archive…</div>
        <div v-else-if="!loadError && !filteredSessions.length" class="px-4 py-6 text-center">
          <p class="text-xs font-medium text-[var(--ui-text-secondary)]">{{ sessionSearch ? 'No matching history sessions' : 'No history sessions yet' }}</p>
          <p class="mt-1 text-xs leading-5 text-[var(--ui-text-muted)]">
            {{
              sessionSearch
                ? 'Try clearing or adjusting your search keywords.'
                : 'No session archive has been written for this workspace yet. Enabling recording only permits saving—AI still needs to call History checkpoint; unrecorded chat text cannot be recovered afterward.'
            }}
          </p>
        </div>
      </div>
    </div>

    <SaveBar :dirty="dirty" :busy="saving" :error="saveError" label="Save History Context" @save="save" />
  </div>
</template>
