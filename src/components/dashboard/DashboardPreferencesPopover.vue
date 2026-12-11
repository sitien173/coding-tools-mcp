<script setup lang="ts">
import { computed } from "vue";
import { SlidersHorizontal } from "@lucide/vue";
import ModalDialog from "../ui/ModalDialog.vue";
import BaseButton from "../ui/BaseButton.vue";
import SegmentedControl from "../ui/SegmentedControl.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";
import type { DashboardDensity, DashboardModuleId } from "$lib/dashboard-preferences";
import { t } from "$lib/i18n";

defineProps<{
  open: boolean;
  density: DashboardDensity;
  hiddenModules: DashboardModuleId[];
}>();
const emit = defineEmits<{
  toggleOpen: [];
  toggleDensity: [];
  toggleModule: [id: DashboardModuleId];
}>();

const modules = computed<Array<[DashboardModuleId, string, string]>>(() => [
  ["focus", t("dashboard.prefs.moduleFocusTitle"), t("dashboard.prefs.moduleFocusDesc")],
  ["workspaces", t("dashboard.prefs.moduleWorkspacesTitle"), t("dashboard.prefs.moduleWorkspacesDesc")],
  ["activity", t("dashboard.prefs.moduleActivityTitle"), t("dashboard.prefs.moduleActivityDesc")],
  ["usage", t("dashboard.prefs.moduleUsageTitle"), t("dashboard.prefs.moduleUsageDesc")],
]);
</script>

<template>
  <BaseButton variant="secondary" size="sm" :title="t('dashboard.prefs.title')" :aria-label="t('dashboard.prefs.buttonAria')" @click="emit('toggleOpen')">
    <SlidersHorizontal :size="14" />
    <span>{{ t("dashboard.prefs.button") }}</span>
  </BaseButton>
  <ModalDialog :open="open" :title="t('dashboard.prefs.title')" :description="t('dashboard.prefs.description')" @close="emit('toggleOpen')">
    <div class="space-y-4">
      <div class="ui-inset flex items-center justify-between gap-4 p-4">
        <div>
          <strong class="block text-sm font-medium text-[var(--ui-text)]">{{ t("dashboard.prefs.densityTitle") }}</strong>
          <span class="mt-0.5 block text-xs text-[var(--ui-text-muted)]">{{ t("dashboard.prefs.densityDesc") }}</span>
        </div>
        <SegmentedControl
          :model-value="density"
          :items="[
            { value: 'comfortable', label: t('dashboard.prefs.densityComfortable') },
            { value: 'compact', label: t('dashboard.prefs.densityCompact') },
          ]"
          :aria-label="t('dashboard.prefs.densityAria')"
          @update:model-value="$event !== density && emit('toggleDensity')"
        />
      </div>

      <div class="ui-inset divide-y divide-[var(--ui-line)] px-4 py-1">
        <div v-for="item in modules" :key="item[0]" class="py-3">
          <ToggleSwitch
            :model-value="!hiddenModules.includes(item[0])"
            :label="item[1]"
            :description="item[2]"
            @update:model-value="emit('toggleModule', item[0])"
          />
        </div>
      </div>
    </div>
  </ModalDialog>
</template>
