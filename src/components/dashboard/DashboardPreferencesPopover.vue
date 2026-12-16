<script setup lang="ts">
import { computed } from "vue";
import { SlidersHorizontal } from "@lucide/vue";
import ModalDialog from "../ui/ModalDialog.vue";
import BaseButton from "../ui/BaseButton.vue";
import SegmentedControl from "../ui/SegmentedControl.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";
import type { DashboardDensity, DashboardModuleId } from "$lib/dashboard-preferences";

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
  ["workspaces", "Workspace Matrix", "View branches and change counts for all projects in one place"],
  ["activity", "Recent Activity", "Aggregate recently archived AI dev session summaries across workspaces"],
  ["usage", "Transfer Usage", "Estimate MCP requests, tool calls, and token trends on demand"],
]);
</script>

<template>
  <BaseButton variant="secondary" size="sm" title="Dashboard Display Preferences" aria-label="Dashboard preferences" @click="emit('toggleOpen')">
    <SlidersHorizontal :size="14" />
    <span>View Preferences</span>
  </BaseButton>
  <ModalDialog :open="open" title="Dashboard Display Preferences" description="Customize home modules and layout density." @close="emit('toggleOpen')">
    <div class="space-y-4">
      <div class="ui-inset flex items-center justify-between gap-4 p-4">
        <div>
          <strong class="block text-sm font-medium text-[var(--ui-text)]">Layout Density</strong>
          <span class="mt-0.5 block text-xs text-[var(--ui-text-muted)]">Compact mode fits more workspaces on screen at once</span>
        </div>
        <SegmentedControl
          :model-value="density"
          :items="[
            { value: 'comfortable', label: 'Comfortable' },
            { value: 'compact', label: 'Compact' },
          ]"
          aria-label="Information density"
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
