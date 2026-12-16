<script setup lang="ts">
import { computed } from "vue";
import { FolderPlus, PlugZap, TerminalSquare } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import ModalDialog from "$src/components/ui/ModalDialog.vue";
import { globalMcpRuntimeState, workspaces } from "$lib/stores/app";

defineProps<{ open: boolean; busy: boolean }>();
const emit = defineEmits<{ add: []; connect: []; close: [] }>();
const hasWorkspace = computed(() => workspaces.value.length > 0);
</script>

<template>
  <ModalDialog :open="open" title="Welcome to Coding Tools MCP" description="Connect AI to your code projects in a few simple steps—no complex network or tool setup required first." :dismissible="!busy" @close="emit('close')">
    <div class="space-y-3">
      <div class="ui-inset flex items-start gap-3 p-3">
        <FolderPlus :size="20" class="shrink-0 text-[var(--ui-accent)]" />
        <div><strong class="text-sm">1. Add Project{{ hasWorkspace ? ' · Added' : "" }}</strong><p class="mt-1 text-xs leading-5 text-[var(--ui-text-secondary)]">Select a folder where you want AI to assist with development.</p></div>
      </div>
      <div class="ui-inset flex items-start gap-3 p-3">
        <PlugZap :size="20" class="shrink-0 text-[var(--ui-accent)]" />
        <div><strong class="text-sm">2. Connect AI Client{{ globalMcpRuntimeState === "running" ? ' · Running' : "" }}</strong><p class="mt-1 text-xs leading-5 text-[var(--ui-text-secondary)]">Start MCP, detect local clients, add the connection, and verify in an AI chat.</p></div>
      </div>
      <div class="ui-inset flex items-start gap-3 p-3">
        <TerminalSquare :size="20" class="shrink-0 text-[var(--ui-accent)]" />
        <div><strong class="text-sm">3. Start Developing</strong><p class="mt-1 text-xs leading-5 text-[var(--ui-text-secondary)]">Uses trusted commands and native process execution scoped to authorized projects by default. Public access and extra permissions are optional.</p></div>
      </div>
      <div class="flex flex-wrap justify-end gap-2">
        <BaseButton variant="ghost" :disabled="busy" @click="emit('close')">Set Up Later</BaseButton>
        <BaseButton v-if="!hasWorkspace" :busy="busy" @click="emit('add')">Choose First Project</BaseButton>
        <BaseButton v-else :disabled="busy" @click="emit('connect')">Continue to Connect AI</BaseButton>
      </div>
    </div>
  </ModalDialog>
</template>
