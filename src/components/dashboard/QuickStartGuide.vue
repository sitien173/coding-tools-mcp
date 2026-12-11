<script setup lang="ts">
import { computed, ref } from "vue";
import { CheckCircle2, ChevronDown, ChevronRight, FolderPlus, PlugZap } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import { globalMcpRuntimeState, workspaces } from "$lib/stores/app";
import { useClipboard } from "$lib/composables/use-clipboard";
import { persistOnboardingState, readOnboardingState } from "$lib/onboarding";
import { t } from "$lib/i18n";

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
const prompt = computed(() => t("dashboard.quickStart.samplePrompt"));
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
        <h2>{{ t("dashboard.quickStart.title") }}</h2>
        <p>{{ t("dashboard.quickStart.subtitle", { n: stepCount }) }}</p>
      </div>
      <BaseButton variant="ghost" size="sm" :aria-expanded="showSteps" @click="toggleGuide">
        <ChevronDown v-if="showSteps" :size="15" /><ChevronRight v-else :size="15" />
        {{ showSteps ? t("dashboard.quickStart.hideGuide") : t("dashboard.quickStart.showGuide") }}
      </BaseButton>
    </div>
    <div v-if="showSteps" class="mt-3 grid gap-2">
      <div class="ui-inset flex flex-wrap items-center gap-3 p-3">
        <CheckCircle2 v-if="hasWorkspace" :size="20" class="text-[var(--ui-success)]" />
        <FolderPlus v-else :size="20" class="text-[var(--ui-accent)]" />
        <div class="min-w-0 flex-1">
          <strong class="text-sm">{{ t("dashboard.quickStart.step1Title") }}</strong>
          <p class="mt-1 text-xs text-[var(--ui-text-secondary)]">{{ hasWorkspace ? t("dashboard.quickStart.step1Added", { n: workspaces.length }) : t("dashboard.quickStart.step1Hint") }}</p>
        </div>
        <BaseButton size="sm" :variant="hasWorkspace ? 'secondary' : 'primary'" @click="emit('add-workspace')">{{ t("dashboard.quickStart.addProject") }}</BaseButton>
      </div>
      <div class="ui-inset flex flex-wrap items-center gap-3 p-3">
        <CheckCircle2 v-if="running" :size="20" class="text-[var(--ui-success)]" />
        <PlugZap v-else :size="20" class="text-[var(--ui-accent)]" />
        <div class="min-w-0 flex-1">
          <strong class="text-sm">{{ t("dashboard.quickStart.step2Title") }}</strong>
          <p class="mt-1 text-xs text-[var(--ui-text-secondary)]">{{ running ? t("dashboard.quickStart.step2Running") : t("dashboard.quickStart.step2Stopped") }}</p>
        </div>
        <BaseButton size="sm" :variant="hasWorkspace ? 'primary' : 'secondary'" @click="emit('open-connection')">{{ running ? t("shell.nav.connectClients") : t("dashboard.quickStart.goToStart") }}</BaseButton>
      </div>
      <div class="ui-inset flex flex-wrap items-center gap-3 p-3">
        <CheckCircle2 v-if="verified" :size="20" class="text-[var(--ui-success)]" />
        <span v-else class="grid h-5 w-5 shrink-0 place-items-center text-xs font-semibold text-[var(--ui-text-muted)]">3</span>
        <div class="min-w-0 flex-1">
          <strong class="text-sm">{{ t("dashboard.quickStart.step3Title") }}{{ verified ? t("dashboard.quickStart.step3Confirmed") : "" }}</strong>
          <p class="mt-1 text-xs text-[var(--ui-text-secondary)]">{{ t("dashboard.quickStart.step3Desc") }}</p>
        </div>
        <BaseButton size="sm" variant="secondary" @click="copyText(prompt, { key: 'quick-start-prompt', label: t('dashboard.quickStart.promptLabel') })">{{ t("dashboard.quickStart.copyPrompt") }}</BaseButton>
        <BaseButton v-if="!verified" size="sm" :disabled="!running || !hasWorkspace" @click="confirmVerified">{{ t("dashboard.quickStart.confirmVerified") }}</BaseButton>
      </div>
    </div>
    <div v-else class="mt-2 flex flex-wrap items-center justify-between gap-2">
      <span class="text-xs text-[var(--ui-text-secondary)]">{{ running ? t("dashboard.quickStart.mcpRunning") : t("dashboard.quickStart.mcpStopped") }} · {{ t("dashboard.quickStart.workspaceCount", { n: workspaces.length }) }}</span>
      <BaseButton size="sm" variant="secondary" @click="emit('open-connection')">{{ t("shell.nav.connectClients") }}</BaseButton>
    </div>
  </GlassCard>
</template>
