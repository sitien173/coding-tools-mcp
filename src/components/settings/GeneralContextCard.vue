<script setup lang="ts">
import { computed, ref } from "vue";
import { ChevronDown, ChevronRight } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import TextAreaField from "$src/components/ui/TextAreaField.vue";
import TextField from "$src/components/ui/TextField.vue";
import AgentContextPicker from "./AgentContextPicker.vue";
import { AGENT_SOURCE_OPTIONS, isSourceRestricted, toggleSource } from "$lib/agent-context";
import type { GlobalAgentContextScanDto } from "$lib/api/agent-context";
import type { GlobalRuntimeSettingsDto } from "$lib/api/settings";
import { t } from "$lib/i18n";

const props = defineProps<{
  runtime: GlobalRuntimeSettingsDto;
  scan: GlobalAgentContextScanDto | null;
  scanning: boolean;
  dirty: boolean;
  saving: boolean;
  error: string;
}>();

const emit = defineEmits<{
  "update-runtime": [patch: Partial<GlobalRuntimeSettingsDto>];
  scan: [];
  save: [];
}>();

const showAdvancedSources = ref(false);

const hasRestrictedSources = computed(
  () =>
    isSourceRestricted(props.runtime.instructionSources) ||
    isSourceRestricted(props.runtime.skillSources),
);

function resetToAutoScan() {
  emit("update-runtime", {
    instructionSources: ["auto"],
    skillSources: ["auto"],
  });
}
</script>

<template>
  <GlassCard>
    <div class="ui-section-heading">
      <div>
        <h2>{{ t("settings.context.title") }}</h2>
        <p>{{ t("settings.context.desc") }}</p>
      </div>
    </div>
    <div class="ui-stack">
      <TextAreaField
        :model-value="runtime.aiInstructions"
        :label="t('settings.context.instructionsLabel')"
        :rows="4"
        :placeholder="t('settings.context.instructionsPlaceholder')"
        @update:model-value="emit('update-runtime', { aiInstructions: $event })"
      />

      <AgentContextPicker
        :instructions="scan?.instructions ?? []"
        :skills="scan?.skills ?? []"
        :disabled-instruction-ids="runtime.disabledInstructionIds"
        :disabled-skill-ids="runtime.disabledSkillIds"
        :scanning="scanning"
        :has-scanned="scan !== null"
        @update:disabled-instruction-ids="emit('update-runtime', { disabledInstructionIds: $event })"
        @update:disabled-skill-ids="emit('update-runtime', { disabledSkillIds: $event })"
        @rescan="emit('scan')"
      />

      <!-- Advanced options: collapsed by default, hides client harness list & custom paths -->
      <div class="ui-inset overflow-hidden">
        <div class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5">
          <button
            type="button"
            class="flex cursor-pointer items-center gap-1.5 text-xs font-medium text-[var(--ui-text-secondary)] transition hover:text-[var(--ui-text)]"
            :aria-expanded="showAdvancedSources"
            @click="showAdvancedSources = !showAdvancedSources"
          >
            <ChevronDown v-if="showAdvancedSources" :size="14" />
            <ChevronRight v-else :size="14" />
            <span>{{ t("settings.context.advancedToggle") }}</span>
          </button>

          <div v-if="hasRestrictedSources" class="flex items-center gap-2">
            <span class="rounded-full border border-amber-500/25 bg-amber-500/10 px-2 py-0.5 text-[10px] font-medium text-amber-700 dark:text-amber-300">
              {{ t("settings.context.restrictedBadge") }}
            </span>
            <BaseButton variant="ghost" size="sm" @click="resetToAutoScan">
              {{ t("settings.context.resetAuto") }}
            </BaseButton>
          </div>
        </div>

        <div v-if="showAdvancedSources" class="space-y-4 border-t border-[var(--ui-line)] p-4">
          <div class="ui-two-col">
            <TextField
              :model-value="runtime.customInstructionPaths"
              :label="t('settings.context.customInstructionsLabel')"
              placeholder="docs/AI_RULES.md"
              @update:model-value="emit('update-runtime', { customInstructionPaths: $event })"
            />
            <TextField
              :model-value="runtime.customSkillPaths"
              :label="t('settings.context.customSkillsLabel')"
              placeholder="~/.agents/skills"
              @update:model-value="emit('update-runtime', { customSkillPaths: $event })"
            />
          </div>

          <div class="ui-two-col border-t border-[var(--ui-line)] pt-3">
            <div>
              <h3 class="mb-2 text-xs font-semibold tracking-wider text-[var(--ui-text-muted)]">{{ t("settings.context.instructionSourcesTitle") }}</h3>
              <label v-for="item in AGENT_SOURCE_OPTIONS" :key="item.value" class="ui-checkbox-row text-xs">
                <input
                  type="checkbox"
                  :checked="runtime.instructionSources.includes(item.value)"
                  @change="emit('update-runtime', { instructionSources: toggleSource(runtime.instructionSources, item.value, ($event.target as HTMLInputElement).checked) })"
                />
                <span>{{ item.label }}</span>
              </label>
            </div>
            <div>
              <h3 class="mb-2 text-xs font-semibold tracking-wider text-[var(--ui-text-muted)]">{{ t("settings.context.skillSourcesTitle") }}</h3>
              <label v-for="item in AGENT_SOURCE_OPTIONS" :key="item.value" class="ui-checkbox-row text-xs">
                <input
                  type="checkbox"
                  :checked="runtime.skillSources.includes(item.value)"
                  @change="emit('update-runtime', { skillSources: toggleSource(runtime.skillSources, item.value, ($event.target as HTMLInputElement).checked) })"
                />
                <span>{{ item.label }}</span>
              </label>
            </div>
          </div>
        </div>
      </div>

      <SaveBar :dirty="dirty" :busy="saving" :error="error" @save="emit('save')" />
    </div>
  </GlassCard>
</template>
