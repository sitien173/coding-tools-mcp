<script setup lang="ts">
import { computed, ref } from "vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import TextAreaField from "$src/components/ui/TextAreaField.vue";
import HighRiskGrantCard from "$src/components/settings/HighRiskGrantCard.vue";
import PortTunnelCard from "$src/components/settings/PortTunnelCard.vue";
import type { GlobalRuntimeSettingsDto } from "$lib/api/settings";
import { t } from "$lib/i18n";

const PERMISSION_OPTIONS = computed(() => [
  { value: "trusted", label: t("settings.permissions.trusted") },
  { value: "safe", label: t("settings.permissions.safe") },
  { value: "dangerous", label: t("settings.permissions.dangerous") },
]);
const advancedOpen = ref(false);

defineProps<{
  runtime: GlobalRuntimeSettingsDto;
  dirty: boolean;
  saving: boolean;
  error: string;
}>();

const emit = defineEmits<{
  "update-runtime": [patch: Partial<GlobalRuntimeSettingsDto>];
  save: [];
}>();
</script>

<template>
  <GlassCard>
    <div class="ui-section-heading">
      <div>
        <h2>{{ t("settings.permissions.title") }}</h2>
        <p>{{ t("settings.permissions.desc") }}</p>
      </div>
    </div>
    <div class="ui-stack">
      <SelectField
        :model-value="runtime.permissionMode"
        :label="t('settings.permissions.modeLabel')"
        :options="PERMISSION_OPTIONS"
        @update:model-value="emit('update-runtime', { permissionMode: $event })"
      />
      <p class="text-xs leading-5 text-[var(--ui-text-secondary)]">{{ t("settings.permissions.nativeDesc") }}</p>
      <div
        v-if="runtime.permissionMode === 'dangerous'"
        class="ui-banner ui-banner--warning text-xs leading-5"
      >
        {{ t("settings.permissions.dangerousWarning") }}
      </div>
      <details class="ui-disclosure" :open="advancedOpen" @toggle="advancedOpen = ($event.target as HTMLDetailsElement).open">
        <summary>{{ t("settings.permissions.advancedSummary") }}</summary>
        <div class="ui-disclosure-body space-y-3">
      <TextAreaField
        v-if="runtime.permissionMode !== 'dangerous'"
        :model-value="runtime.allowedCommands"
        :label="t('settings.permissions.allowedCommandsLabel')"
        :rows="4"
        placeholder="git,npm,pnpm,node,cargo,python3,..."
        @update:model-value="emit('update-runtime', { allowedCommands: $event })"
      />
      <TextAreaField
        :model-value="runtime.executablePaths"
        :label="t('settings.permissions.executablePathsLabel')"
        :rows="5"
        mono
        placeholder="/opt/homebrew/bin&#10;/usr/local/bin&#10;~/.cargo/bin"
        @update:model-value="emit('update-runtime', { executablePaths: $event })"
      />
        </div>
      </details>
      <SaveBar :dirty="dirty" :busy="saving" :error="error" @save="emit('save')" />
      <HighRiskGrantCard />
      <PortTunnelCard />
    </div>
  </GlassCard>
</template>
