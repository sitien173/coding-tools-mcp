<script setup lang="ts">
import { useRouter } from "vue-router";
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { Code2, GitBranch, RefreshCw, Sparkles } from "@lucide/vue";
import BaseButton from "../ui/BaseButton.vue";
import GlassCard from "../ui/GlassCard.vue";
import StatusPill from "../ui/StatusPill.vue";
import EmptyState from "../ui/EmptyState.vue";
import { useClipboard } from "$lib/composables/use-clipboard";
import {
  getCachedDetectedIdes,
  getCachedWorkspaceActivityMetrics,
  globalResourceState,
  peekCachedGlobalMcpOverview,
  peekCachedWorkspaceActivityMetrics,
  useWorkspaceStatus,
} from "$lib/workspace-status-cache";
import { openWorkspaceInIde, type DetectedIdeDto } from "$lib/api/workspaces";
import { t } from "$lib/i18n";
import { showToast } from "$lib/stores/toast";
import { statusPresentation, taskFocus } from "$lib/ui-model";
import type { WorkspaceProfile } from "$lib/types";
import type { WorkspaceTab } from "$lib/workspace-page";

const router = useRouter();
const props = defineProps<{
  workspaceId: string;
  profile: WorkspaceProfile;
}>();
const emit = defineEmits<{
  navigate: [tab: WorkspaceTab];
}>();

const { planning, git, query, gitQuery, refresh } = useWorkspaceStatus(() => props.workspaceId, { git: true, global: true });
const focus = computed(() => taskFocus(planning.value));
const ides = ref<DetectedIdeDto[]>([]);
const globalQuery = computed(globalResourceState);
const activity = computed(() => peekCachedWorkspaceActivityMetrics(props.workspaceId));
const activityError = ref("");

async function loadActivity() {
  try {
    await getCachedWorkspaceActivityMetrics(props.workspaceId, true);
    activityError.value = "";
  } catch (e) {
    activityError.value = String(e);
  }
}

const mcp = computed(() => peekCachedGlobalMcpOverview());
const effectivePermission = computed(() => props.profile.runtime.inherit_global_execution_policy
  ? (globalQuery.value.error || globalQuery.value.stale ? undefined : mcp.value?.globalPermissionMode)
  : props.profile.runtime.permission_mode);
const changes = computed(() =>
  git.value ? (git.value.available ? git.value.changedFiles : 0) + git.value.subRepositories.reduce((n, r) => n + r.changedFiles, 0) : null,
);
const pending = computed(() => [...(planning.value?.plans ?? []), ...(planning.value?.goals ?? [])].filter((i) => i.status === "awaiting_acceptance"));
const { copyText } = useClipboard(1600);
const projectPrompt = computed(() => t("workspace.overview.projectPrompt", { name: props.profile.name, id: props.workspaceId }));

async function openIde(id: string) {
  try {
    await openWorkspaceInIde(props.workspaceId, id);
  } catch (e) {
    showToast(String(e), { kind: "error" });
  }
}

let overviewDisposed = false;
onBeforeUnmount(() => {
  overviewDisposed = true;
});

onMounted(() => {
  void getCachedDetectedIdes()
    .then((v) => {
      if (!overviewDisposed) ides.value = v;
    })
    .catch((err) => {
      console.warn("[WorkspaceOverview] failed to detect installed IDEs:", err);
    });
});
</script>

<template>
  <div class="ui-stack">
    <div v-if="query.error || query.stale || gitQuery.error" class="ui-banner ui-banner--warning" role="status">
      <span>{{ query.error || gitQuery.error ? t("workspace.overview.summaryFailed", { error: query.error || gitQuery.error || "" }) : t("workspace.overview.summaryStale") }}</span>
      <BaseButton variant="secondary" size="sm" @click="refresh">{{ t("common.retry") }}</BaseButton>
    </div>

    <GlassCard>
      <div class="ui-section-heading">
        <div><h2>{{ t("workspace.overview.startDevTitle") }}</h2><p>{{ t("workspace.overview.startDevDesc") }}</p></div>
      </div>
      <p class="text-xs text-[var(--ui-text-secondary)]">{{ t("workspace.overview.currentPermission", { perm: effectivePermission === "trusted" ? t("workspace.overview.permTrusted") : effectivePermission === "dangerous" ? t("workspace.overview.permDangerous") : effectivePermission === "safe" ? t("workspace.overview.permSafe") : t("workspace.overview.permPending") }) }}</p>
      <div class="mt-3 flex flex-wrap gap-2">
        <BaseButton size="sm" @click="copyText(projectPrompt, { key: 'project-prompt', label: t('workspace.overview.projectPromptLabel') })">{{ t("workspace.overview.copyProjectPrompt") }}</BaseButton>
        <BaseButton size="sm" variant="secondary" @click="router.push('/settings/connection')">{{ t("workspace.overview.connectClients") }}</BaseButton>
        <BaseButton size="sm" variant="secondary" @click="emit('navigate', 'changes')">{{ t("workspace.overview.viewChanges") }}</BaseButton>
      </div>
    </GlassCard>

    <GlassCard v-if="pending.length || planning?.execution.last_error">
      <div class="ui-section-heading">
        <div>
          <h2>{{ t("workspace.overview.attentionTitle") }}</h2>
          <p>{{ t("workspace.overview.attentionDesc") }}</p>
        </div>
      </div>
      <div class="space-y-1">
        <button
          v-for="item in pending"
          :key="item.id"
          class="ui-list-action"
          @click="router.push({ path: `/workspace/${workspaceId}/planning`, query: { item: item.id } })"
        >
          <span>
            <strong>{{ t("workspace.overview.pendingReviewTitle", { title: item.title }) }}</strong>
            <small>{{ t("workspace.overview.pendingReviewDesc") }}</small>
          </span>
          <span>{{ t("workspace.overview.goToReview") }}</span>
        </button>
        <button v-if="planning?.execution.last_error" class="ui-list-action" @click="emit('navigate', 'diagnostics')">
          <span>
            <strong>{{ t("workspace.overview.recentExecIssue") }}</strong>
            <small>{{ planning.execution.last_error }}</small>
          </span>
          <span>{{ t("workspace.overview.viewDiagnostics") }}</span>
        </button>
      </div>
    </GlassCard>

    <GlassCard v-if="focus.plan || focus.goal || planning?.execution.state === 'blocked' || planning?.execution.state === 'failed'" variant="focal">
      <div class="ui-section-heading">
        <div class="inline-flex items-center gap-2">
          <span class="grid h-7 w-7 place-items-center rounded-full bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
            <Sparkles :size="14" />
          </span>
          <h2>{{ t("workspace.overview.focusTitle") }}</h2>
        </div>
        <StatusPill
          v-if="focus.plan || focus.goal"
          :status="query.error || query.stale ? 'unknown' : (focus.plan?.status ?? focus.goal?.status)"
        />
        <StatusPill
          v-else
          :status="query.error || query.stale ? 'unknown' : (planning?.execution.state === 'blocked' || planning?.execution.state === 'failed' ? planning.execution.state : 'idle')"
          :label="query.error || query.stale ? undefined : (planning?.execution.state === 'blocked' || planning?.execution.state === 'failed' ? undefined : t('workspace.overview.idleLabel'))"
        />
      </div>

      <template v-if="focus.plan || focus.goal">
        <h3 class="ui-focus-title">{{ focus.title }}</h3>
        <p class="ui-secondary line-clamp-2 text-sm">{{ focus.detail }}</p>
        <div v-if="focus.step" class="ui-inset mt-4 px-3.5 py-2.5 text-xs text-[var(--ui-text-secondary)]">
          <span class="text-[var(--ui-text-muted)]">{{ t("workspace.overview.currentStepLabel") }}</span>
          <strong class="font-medium text-[var(--ui-text)]">{{ focus.step.title }}</strong>
        </div>
        <div class="mt-4 flex items-center justify-between text-xs text-[var(--ui-text-muted)]">
          <span>{{ focus.progress.label }}</span>
          <span class="font-mono font-medium text-[var(--ui-text-secondary)]">{{ focus.progress.percent }}%</span>
        </div>
        <div class="ui-progress">
          <span :style="{ width: focus.progress.percent + '%' }" />
        </div>
        <div class="ui-actions mt-5">
          <BaseButton @click="emit('navigate', 'planning')">{{ t("workspace.overview.viewTaskDetails") }}</BaseButton>
          <BaseButton variant="secondary" @click="emit('navigate', 'changes')">{{ t("workspace.overview.viewChangesEvidence") }}</BaseButton>
        </div>
      </template>
      <div v-else class="ui-inset flex items-center justify-between gap-4 px-4 py-3.5 text-xs">
        <div class="min-w-0">
          <strong class="block text-sm font-semibold text-[var(--ui-text)]">{{ query.loading ? t("workspace.overview.loadingTasks") : t("workspace.overview.noTask") }}</strong>
          <p class="mt-0.5 text-[var(--ui-text-muted)]">{{ t("workspace.overview.noTaskDesc") }}</p>
        </div>
        <BaseButton variant="secondary" size="sm" @click="emit('navigate', 'planning')">{{ t("workspace.overview.viewTaskList") }}</BaseButton>
      </div>
    </GlassCard>

    <div class="ui-main-grid">
      <GlassCard>
        <div class="ui-section-heading">
          <div>
            <h2>{{ t("workspace.overview.codeAndSessionsTitle") }}</h2>
            <p>{{ t("workspace.overview.codeAndSessionsDesc") }}</p>
          </div>
          <BaseButton variant="ghost" size="sm" @click="refresh">
            <RefreshCw :size="13" /> {{ t("common.refresh") }}
          </BaseButton>
        </div>

        <div class="ui-inset mb-3.5 flex items-center justify-between gap-3 px-3.5 py-2.5">
          <div class="flex min-w-0 items-center gap-2.5">
            <span class="grid h-7 w-7 shrink-0 place-items-center rounded-lg bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
              <GitBranch :size="14" />
            </span>
            <div class="min-w-0">
              <span class="block text-[11px] text-[var(--ui-text-muted)]">{{ t("workspace.overview.currentBranch") }}</span>
              <strong
                class="block truncate font-mono text-sm font-semibold text-[var(--ui-text)]"
                :title="git?.available ? git.branch || t('workspace.overview.detachedHead') : undefined"
              >
                {{ git?.available ? git.branch || t("workspace.overview.detachedHead") : git?.subRepositories.length ? t("workspace.overview.subReposCount", { n: git.subRepositories.length }) : t("workspace.overview.notGitRepo") }}
              </strong>
            </div>
          </div>
          <span
            v-if="git?.available && (git.ahead > 0 || git.behind > 0)"
            class="shrink-0 whitespace-nowrap rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface)] px-2.5 py-0.5 font-mono text-[11px] text-[var(--ui-text-secondary)]"
          >
            ↑{{ git.ahead }} ↓{{ git.behind }}
          </span>
        </div>

        <div class="grid grid-cols-3 gap-3">
          <button class="ui-metric-action" @click="emit('navigate', 'changes')">
            <span class="block whitespace-nowrap text-xs text-[var(--ui-text-muted)]">{{ t("workspace.overview.changedFiles") }}</span>
            <strong class="mt-1.5 block text-2xl font-semibold tabular-nums leading-tight">{{ changes ?? "—" }}</strong>
          </button>
          <div class="ui-inset px-4 py-3.5">
            <span class="block whitespace-nowrap text-xs text-[var(--ui-text-muted)]">{{ t("workspace.overview.activeSessions") }}</span>
            <strong class="mt-1.5 block text-2xl font-semibold tabular-nums leading-tight">{{ mcp?.sessions.filter((s) => s.workspaceId === workspaceId).length ?? "—" }}</strong>
          </div>
          <button class="ui-metric-action" @click="emit('navigate', 'planning')">
            <span class="block whitespace-nowrap text-xs text-[var(--ui-text-muted)]">{{ t("workspace.overview.verificationRecords") }}</span>
            <strong class="mt-1.5 block text-2xl font-semibold tabular-nums leading-tight">{{ planning?.execution.verification.length ?? "—" }}</strong>
          </button>
        </div>

        <p v-if="git?.lastCommit" class="ui-inset mt-3.5 truncate px-3.5 py-2.5 font-mono text-xs text-[var(--ui-text-secondary)]" :title="git.lastCommit">
          {{ t("workspace.overview.lastCommit", { commit: git.lastCommit }) }}
        </p>

        <div v-if="ides.length" class="ui-actions mt-4">
          <BaseButton v-for="ide in ides" :key="ide.id" variant="secondary" size="sm" @click="openIde(ide.id)">
            <Code2 :size="13" /> {{ t("workspace.overview.openInIde", { name: ide.name }) }}
          </BaseButton>
        </div>

        <details v-if="git?.subRepositories.length" class="ui-disclosure mt-4">
          <summary>{{ t("workspace.overview.subRepoStatus", { n: git.subRepositories.length }) }}</summary>
          <div class="ui-disclosure-body">
            <div v-for="repo in git.subRepositories" :key="repo.path" class="ui-data-row text-xs">
              <span>{{ repo.name }} · {{ repo.branch || t("workspace.overview.detachedHead") }}</span>
              <span class="font-mono">{{ t("workspace.overview.subRepoChanges", { n: repo.changedFiles }) }} · ↑{{ repo.ahead }} ↓{{ repo.behind }}</span>
            </div>
          </div>
        </details>
      </GlassCard>

      <GlassCard>
        <div class="ui-section-heading">
          <div>
            <h2>{{ t("workspace.overview.policyOverviewTitle") }}</h2>
            <p>{{ t("workspace.overview.policyOverviewDesc") }}</p>
          </div>
          <BaseButton variant="secondary" size="sm" @click="router.push({ path: `/workspace/${workspaceId}/settings`, query: { panel: 'policy' } })">{{ t("workspace.overview.adjustConfig") }}</BaseButton>
        </div>
        <p v-if="globalQuery.error || globalQuery.stale" class="ui-muted mb-2">{{ t("workspace.overview.globalSummaryStale") }}</p>
        <details class="ui-disclosure">
          <summary>{{ t("workspace.overview.viewPolicyDetails") }}</summary>
          <div class="ui-disclosure-body policy-overview-grid">
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">{{ t("workspace.overview.globalMcpService") }}</span>
            <StatusPill :status="globalQuery.error || globalQuery.stale ? 'unknown' : mcp?.state" />
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">{{ t("workspace.overview.executionMode") }}</span>
            <strong class="font-medium">{{ statusPresentation(planning?.mode).label }}</strong>
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">{{ t("workspace.overview.toolProfile") }}</span>
            <strong class="font-medium">{{ statusPresentation(profile.runtime.tool_profile).label }}</strong>
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">{{ t("workspace.overview.permissionSource") }}</span>
            <strong class="font-medium">{{ profile.runtime.inherit_global_execution_policy ? t("workspace.overview.sourceInherit") : t("workspace.overview.sourceOverride") }}</strong>
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">{{ t("workspace.overview.effectiveCmdPerm") }}</span>
            <strong class="font-medium">{{ effectivePermission === "dangerous" ? t("workspace.overview.fullCmdPerm") : effectivePermission ? statusPresentation(effectivePermission).label : t("workspace.overview.permPending") }}</strong>
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">{{ t("workspace.overview.devHistoryRecording") }}</span>
            <strong class="font-medium">{{ profile.runtime.history_recording === false ? t("workspace.overview.recordingOff") : t("workspace.overview.recordingOn") }}</strong>
          </div>
          </div>
          <p class="ui-muted mt-3.5 leading-relaxed">{{ t("workspace.overview.verificationNote") }}</p>
        </details>
      </GlassCard>
    </div>

    <details class="ui-disclosure" @toggle="($event.target as HTMLDetailsElement).open && loadActivity()">
      <summary>{{ t("workspace.overview.activityStatsTitle") }} <span class="ui-muted">{{ t("workspace.overview.onDemandRead") }}</span></summary>
      <div class="ui-disclosure-body">
        <p v-if="activityError" class="ui-danger text-xs" role="alert">{{ t("workspace.overview.activityUpdateFailed", { error: activityError }) }}</p>
        <div v-if="activity" class="ui-metric-grid">
          <div>
            <span>{{ t("workspace.overview.recordedOps") }}</span>
            <strong>{{ activity.totalOperations }}</strong>
          </div>
          <div>
            <span>{{ t("workspace.overview.filesTouched") }}</span>
            <strong>{{ activity.totalFiles }}</strong>
          </div>
          <div>
            <span>{{ t("workspace.overview.totalAdditions") }}</span>
            <strong class="text-[var(--ui-success)]">+{{ activity.totalAdditions }}</strong>
          </div>
          <div>
            <span>{{ t("workspace.overview.totalDeletions") }}</span>
            <strong class="text-[var(--ui-danger)]">−{{ activity.totalDeletions }}</strong>
          </div>
        </div>
        <EmptyState v-else :title="t('workspace.overview.noActivityTitle')" :description="t('workspace.overview.noActivityDesc')" />
      </div>
    </details>
  </div>
</template>

<style scoped>
.policy-overview-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0 24px;
}

@container subnav-stage (min-width: 560px) and (max-width: 820px) {
  .policy-overview-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
