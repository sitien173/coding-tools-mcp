<script setup lang="ts">
import { computed } from "vue";
import { FolderPlus, PlugZap, TerminalSquare } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import ModalDialog from "$src/components/ui/ModalDialog.vue";
import { globalMcpRuntimeState, workspaces } from "$lib/stores/app";
import { t } from "$lib/i18n";

defineProps<{ open: boolean; busy: boolean }>();
const emit = defineEmits<{ add: []; connect: []; close: [] }>();
const hasWorkspace = computed(() => workspaces.value.length > 0);
</script>

<template>
  <ModalDialog :open="open" :title="t('dashboard.welcome.title')" :description="t('dashboard.welcome.description')" :dismissible="!busy" @close="emit('close')">
    <div class="space-y-3">
      <div class="ui-inset flex items-start gap-3 p-3">
        <FolderPlus :size="20" class="shrink-0 text-[var(--ui-accent)]" />
        <div><strong class="text-sm">{{ t("dashboard.welcome.step1Title") }}{{ hasWorkspace ? t("dashboard.welcome.step1Added") : "" }}</strong><p class="mt-1 text-xs leading-5 text-[var(--ui-text-secondary)]">{{ t("dashboard.welcome.step1Desc") }}</p></div>
      </div>
      <div class="ui-inset flex items-start gap-3 p-3">
        <PlugZap :size="20" class="shrink-0 text-[var(--ui-accent)]" />
        <div><strong class="text-sm">{{ t("dashboard.welcome.step2Title") }}{{ globalMcpRuntimeState === "running" ? t("dashboard.welcome.step2Running") : "" }}</strong><p class="mt-1 text-xs leading-5 text-[var(--ui-text-secondary)]">{{ t("dashboard.welcome.step2Desc") }}</p></div>
      </div>
      <div class="ui-inset flex items-start gap-3 p-3">
        <TerminalSquare :size="20" class="shrink-0 text-[var(--ui-accent)]" />
        <div><strong class="text-sm">{{ t("dashboard.welcome.step3Title") }}</strong><p class="mt-1 text-xs leading-5 text-[var(--ui-text-secondary)]">{{ t("dashboard.welcome.step3Desc") }}</p></div>
      </div>
      <div class="flex flex-wrap justify-end gap-2">
        <BaseButton variant="ghost" :disabled="busy" @click="emit('close')">{{ t("dashboard.welcome.later") }}</BaseButton>
        <BaseButton v-if="!hasWorkspace" :busy="busy" @click="emit('add')">{{ t("dashboard.welcome.chooseFirst") }}</BaseButton>
        <BaseButton v-else :disabled="busy" @click="emit('connect')">{{ t("dashboard.welcome.continueConnect") }}</BaseButton>
      </div>
    </div>
  </ModalDialog>
</template>
