<script setup lang="ts">
import { computed } from "vue";
import { Folder } from "@lucide/vue";
import type { WorkspaceProfile } from "$lib/types";
import { peekCachedWorkspaceGitSummary } from "$lib/workspace-status-cache";
import { t } from "$lib/i18n";

const props = defineProps<{
  workspace: WorkspaceProfile;
  active?: boolean;
}>();
defineEmits<{ click: [] }>();

// The sidebar is always mounted. Never start one Git poller per item.
// It shows last known data and lets the active page refresh on demand.
const git = computed(() => peekCachedWorkspaceGitSummary(props.workspace.id));
const gitMeta = computed(() => {
  if (!git.value) return null;
  if (git.value.available) {
    const branch = git.value.branch || "HEAD";
    return git.value.changedFiles > 0 ? `${branch} · ${git.value.changedFiles}` : branch;
  }
  if (git.value.subRepositories.length) return t("workspaceNav.subRepos", { n: git.value.subRepositories.length });
  return null;
});
const subtitle = computed(() => {
  if (gitMeta.value) return gitMeta.value;
  return props.workspace.path.split(/[\\/]/).filter(Boolean).slice(-2).join("/");
});
</script>

<template>
  <button
    type="button"
    class="ui-workspace-nav group"
    :class="{ active }"
    :aria-current="active ? 'page' : undefined"
    :title="workspace.path"
    @click="$emit('click')"
  >
    <div
      class="mt-0.5 grid h-8 w-8 shrink-0 place-items-center rounded-[11px] border transition-colors"
      :class="
        active
          ? 'border-[var(--ui-accent)]/25 bg-[var(--ui-accent)]/12 text-[var(--ui-accent)]'
          : 'border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] text-[var(--ui-text-secondary)] group-hover:text-[var(--ui-text)]'
      "
    >
      <Folder :size="15" class="!mt-0" />
    </div>
    <span class="min-w-0 flex-1">
      <span class="flex items-center justify-between gap-2">
        <strong class="truncate">{{ workspace.name }}</strong>
      </span>
      <small class="truncate">{{ subtitle }}</small>
    </span>
  </button>
</template>
