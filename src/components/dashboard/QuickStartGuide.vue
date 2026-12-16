<script setup lang="ts">
import { computed, ref } from "vue";
import { CheckCircle2, ChevronDown, ChevronRight, FolderPlus, PlugZap } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import { globalMcpRuntimeState, workspaces } from "$lib/stores/app";
import { useClipboard } from "$lib/composables/use-clipboard";
import { persistOnboardingState, readOnboardingState } from "$lib/onboarding";

const emit = defineEmits<{ "add-workspace": []; "open-connection": [] }>();
const { copyText } = useClipboard(1600);
const hasWorkspace = computed(() => workspaces.value.length > 0);
const running = computed(() => globalMcpRuntimeState.value === "running");
const STORAGE_KEY = "coding-tools.quick-start-dismissed";
function readDismissed() {
  try { return localStorage.getItem(STORAGE_KEY) === "1"; } catch { return false; }
}
const verified = ref(readOnboardingState() === "completed");
const showSteps = ref(!verified.value && !readDismissed());
const prompt = computed(() => "Please call Coding Tools MCP's workspace_list to list accessible projects, then let me choose a workspace.");
const stepCount = computed(() => Number(hasWorkspace.value) + Number(running.value) + Number(verified.value));

function confirmVerified() {
  if (!running.value || !hasWorkspace.value) return;
  verified.value = true;
  showSteps.value = false;
  persistOnboardingState("completed");
}

function toggleGuide() {
  showSteps.value = !showSteps.value;
  try { localStorage.setItem(STORAGE_KEY, showSteps.value ? "0" : "1"); } catch { /* storage unavailable */ }
}
</script>

<template>
  <GlassCard>
    <div class="ui-section-heading">
      <div>
        <h2>Get Started with Coding Tools MCP</h2>
        <p>{{ `Connect your AI client to your code projects · ${stepCount}/3 steps` }}</p>
      </div>
      <BaseButton variant="ghost" size="sm" :aria-expanded="showSteps" @click="toggleGuide">
        <ChevronDown v-if="showSteps" :size="15" /><ChevronRight v-else :size="15" />
        {{ showSteps ? 'Hide Guide' : 'Setup Guide' }}
      </BaseButton>
    </div>
    <div v-if="showSteps" class="mt-3 grid gap-2">
      <div class="ui-inset flex flex-wrap items-center gap-3 p-3">
        <CheckCircle2 v-if="hasWorkspace" :size="20" class="text-[var(--ui-success)]" />
        <FolderPlus v-else :size="20" class="text-[var(--ui-accent)]" />
        <div class="min-w-0 flex-1">
          <strong class="text-sm">1. Add a Project</strong>
          <p class="mt-1 text-xs text-[var(--ui-text-secondary)]">{{ hasWorkspace ? `${workspaces.length} workspaces added` : 'Choose the folder containing your code; share only the projects you want to develop.' }}</p>
        </div>
        <BaseButton size="sm" :variant="hasWorkspace ? 'secondary' : 'primary'" @click="emit('add-workspace')">Add Project</BaseButton>
      </div>
      <div class="ui-inset flex flex-wrap items-center gap-3 p-3">
        <CheckCircle2 v-if="running" :size="20" class="text-[var(--ui-success)]" />
        <PlugZap v-else :size="20" class="text-[var(--ui-accent)]" />
        <div class="min-w-0 flex-1">
          <strong class="text-sm">{{ '2. Start MCP & Connect AI' }}</strong>
          <p class="mt-1 text-xs text-[var(--ui-text-secondary)]">{{ running ? 'Local service is running; next, add the connection in your AI client.' : 'Start the service on the Connection page. Local use requires no public tunnel.' }}</p>
        </div>
        <BaseButton size="sm" :variant="hasWorkspace ? 'primary' : 'secondary'" @click="emit('open-connection')">{{ running ? 'Connect AI Clients' : 'Start Service' }}</BaseButton>
      </div>
      <div class="ui-inset flex flex-wrap items-center gap-3 p-3">
        <CheckCircle2 v-if="verified" :size="20" class="text-[var(--ui-success)]" />
        <span v-else class="grid h-5 w-5 shrink-0 place-items-center text-xs font-semibold text-[var(--ui-text-muted)]">3</span>
        <div class="min-w-0 flex-1">
          <strong class="text-sm">3. Verify in AI Chat{{ verified ? ' · Confirmed by you' : "" }}</strong>
          <p class="mt-1 text-xs text-[var(--ui-text-secondary)]">Send the verification prompt after connecting; setup is complete once the AI lists your projects.</p>
        </div>
        <BaseButton size="sm" variant="secondary" @click="copyText(prompt, { key: 'quick-start-prompt', label: 'verification prompt' })">Copy Verification Prompt</BaseButton>
        <BaseButton v-if="!verified" size="sm" :disabled="!running || !hasWorkspace" @click="confirmVerified">I've Verified</BaseButton>
      </div>
    </div>
    <div v-else class="mt-2 flex flex-wrap items-center justify-between gap-2">
      <span class="text-xs text-[var(--ui-text-secondary)]">{{ running ? 'MCP service running' : 'MCP service not running' }} · {{ `${workspaces.length} workspaces` }}</span>
      <BaseButton size="sm" variant="secondary" @click="emit('open-connection')">Connect AI Clients</BaseButton>
    </div>
  </GlassCard>
</template>
