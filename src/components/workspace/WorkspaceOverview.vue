<script setup lang="ts">
import { useRouter } from "vue-router";
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { Code2, GitBranch, RefreshCw } from "@lucide/vue";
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
import { showToast } from "$lib/stores/toast";
import { statusPresentation } from "$lib/ui-model";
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

const { git, gitQuery, refresh } = useWorkspaceStatus(() => props.workspaceId, { git: true, global: true });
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
const { copyText } = useClipboard(1600);
const projectPrompt = computed(() => `Please enter workspace ${props.profile.name} (workspace_id: ${props.workspaceId}) via Coding Tools MCP, inspect the project structure and Git status first without modifying files, and wait for my next task.`);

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
    <div v-if="gitQuery.error" class="ui-banner ui-banner--warning" role="status">
      <span>{{ `Summary update failed—showing previous data. ${gitQuery.error}` }}</span>
      <BaseButton variant="secondary" size="sm" @click="refresh">Retry</BaseButton>
    </div>

    <GlassCard>
      <div class="ui-section-heading">
        <div><h2>Start Developing</h2><p>Select this project in a connected AI client and describe what you want to build.</p></div>
      </div>
      <p class="text-xs text-[var(--ui-text-secondary)]">{{ `Current permission: ${effectivePermission === "trusted" ? 'Trusted Commands' : effectivePermission === "dangerous" ? 'Full Command Access (Workspace)' : effectivePermission === "safe" ? 'Restricted Safe' : 'Pending'} · Native process execution` }}</p>
      <div class="mt-3 flex flex-wrap gap-2">
        <BaseButton size="sm" @click="copyText(projectPrompt, { key: 'project-prompt', label: 'Project access prompt' })">Copy Project Prompt</BaseButton>
        <BaseButton size="sm" variant="secondary" @click="router.push('/settings/connection')">Connect AI Clients</BaseButton>
        <BaseButton size="sm" variant="secondary" @click="emit('navigate', 'changes')">View Code Changes</BaseButton>
      </div>
    </GlassCard>

    <div class="ui-main-grid">
      <GlassCard>
        <div class="ui-section-heading">
          <div>
            <h2>{{ 'Code & Active Sessions' }}</h2>
            <p>Git working tree status and MCP sessions currently bound to this workspace.</p>
          </div>
          <BaseButton variant="ghost" size="sm" @click="refresh">
            <RefreshCw :size="13" /> Refresh
          </BaseButton>
        </div>

        <div class="ui-inset mb-3.5 flex items-center justify-between gap-3 px-3.5 py-2.5">
          <div class="flex min-w-0 items-center gap-2.5">
            <span class="grid h-7 w-7 shrink-0 place-items-center rounded-lg bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
              <GitBranch :size="14" />
            </span>
            <div class="min-w-0">
              <span class="block text-[11px] text-[var(--ui-text-muted)]">Current Branch</span>
              <strong
                class="block truncate font-mono text-sm font-semibold text-[var(--ui-text)]"
                :title="git?.available ? git.branch || 'Detached HEAD' : undefined"
              >
                {{ git?.available ? git.branch || 'Detached HEAD' : git?.subRepositories.length ? `${git.subRepositories.length} sub-repos` : 'Not a Git repo' }}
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

        <div class="grid grid-cols-2 gap-3">
          <button class="ui-metric-action" @click="emit('navigate', 'changes')">
            <span class="block whitespace-nowrap text-xs text-[var(--ui-text-muted)]">Changed Files</span>
            <strong class="mt-1.5 block text-2xl font-semibold tabular-nums leading-tight">{{ changes ?? "—" }}</strong>
          </button>
          <div class="ui-inset px-4 py-3.5">
            <span class="block whitespace-nowrap text-xs text-[var(--ui-text-muted)]">Active Sessions</span>
            <strong class="mt-1.5 block text-2xl font-semibold tabular-nums leading-tight">{{ mcp?.sessions.filter((s) => s.workspaceId === workspaceId).length ?? "—" }}</strong>
          </div>
        </div>

        <p v-if="git?.lastCommit" class="ui-inset mt-3.5 truncate px-3.5 py-2.5 font-mono text-xs text-[var(--ui-text-secondary)]" :title="git.lastCommit">
          {{ `Latest commit · ${git.lastCommit}` }}
        </p>

        <div v-if="ides.length" class="ui-actions mt-4">
          <BaseButton v-for="ide in ides" :key="ide.id" variant="secondary" size="sm" @click="openIde(ide.id)">
            <Code2 :size="13" /> {{ `Open in ${ide.name}` }}
          </BaseButton>
        </div>

        <details v-if="git?.subRepositories.length" class="ui-disclosure mt-4">
          <summary>{{ `Sub-repositories · ${git.subRepositories.length}` }}</summary>
          <div class="ui-disclosure-body">
            <div v-for="repo in git.subRepositories" :key="repo.path" class="ui-data-row text-xs">
              <span>{{ repo.name }} · {{ repo.branch || 'Detached HEAD' }}</span>
              <span class="font-mono">{{ `${repo.changedFiles} changes` }} · ↑{{ repo.ahead }} ↓{{ repo.behind }}</span>
            </div>
          </div>
        </details>
      </GlassCard>

      <GlassCard>
        <div class="ui-section-heading">
          <div>
            <h2>Execution Policy Overview</h2>
            <p>Active permission and recording mode.</p>
          </div>
          <BaseButton variant="secondary" size="sm" @click="router.push({ path: `/workspace/${workspaceId}/settings`, query: { panel: 'policy' } })">Adjust Config</BaseButton>
        </div>
        <p v-if="globalQuery.error || globalQuery.stale" class="ui-muted mb-2">Global runtime summary needs refresh.</p>
        <details class="ui-disclosure">
          <summary>View detailed execution policy</summary>
          <div class="ui-disclosure-body policy-overview-grid">
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">Global MCP Service</span>
            <StatusPill :status="globalQuery.error || globalQuery.stale ? 'unknown' : mcp?.state" />
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">Tool Profile</span>
            <strong class="font-medium">{{ statusPresentation(profile.runtime.tool_profile).label }}</strong>
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">Permission Source</span>
            <strong class="font-medium">{{ profile.runtime.inherit_global_execution_policy ? 'Inherit Global' : 'Workspace Override' }}</strong>
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">Effective Command Permission</span>
            <strong class="font-medium">{{ effectivePermission === "dangerous" ? 'Full Command Access' : effectivePermission ? statusPresentation(effectivePermission).label : 'Pending' }}</strong>
          </div>
          <div class="ui-data-row text-sm">
            <span class="text-[var(--ui-text-secondary)]">Dev History Recording</span>
            <strong class="font-medium">{{ profile.runtime.history_recording === false ? 'Off' : 'On' }}</strong>
          </div>
          </div>
        </details>
      </GlassCard>
    </div>

    <details class="ui-disclosure" @toggle="($event.target as HTMLDetailsElement).open && loadActivity()">
      <summary>Cumulative Change Activity <span class="ui-muted">Loaded on demand</span></summary>
      <div class="ui-disclosure-body">
        <p v-if="activityError" class="ui-danger text-xs" role="alert">{{ `Update failed: ${activityError}` }}</p>
        <div v-if="activity" class="ui-metric-grid">
          <div>
            <span>Recorded Operations</span>
            <strong>{{ activity.totalOperations }}</strong>
          </div>
          <div>
            <span>Files Touched</span>
            <strong>{{ activity.totalFiles }}</strong>
          </div>
          <div>
            <span>Total Lines Added</span>
            <strong class="text-[var(--ui-success)]">+{{ activity.totalAdditions }}</strong>
          </div>
          <div>
            <span>Total Lines Deleted</span>
            <strong class="text-[var(--ui-danger)]">−{{ activity.totalDeletions }}</strong>
          </div>
        </div>
        <EmptyState v-else title="No activity stats yet" description="AI edit operations recorded while history recording is enabled will be summarized here." />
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
