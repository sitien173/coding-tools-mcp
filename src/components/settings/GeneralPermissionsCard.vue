<script setup lang="ts">
import { computed, ref } from "vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import TextAreaField from "$src/components/ui/TextAreaField.vue";
import HighRiskGrantCard from "$src/components/settings/HighRiskGrantCard.vue";
import PortTunnelCard from "$src/components/settings/PortTunnelCard.vue";
import type { GlobalRuntimeSettingsDto } from "$lib/api/settings";

const PERMISSION_OPTIONS = computed(() => [
  { value: "trusted", label: "Trusted commands (Recommended)" },
  { value: "safe", label: "Safe restricted" },
  { value: "dangerous", label: "All commands (Workspace-scoped)" },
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
        <h2>{{ 'Default Permissions & Command Allowlist' }}</h2>
        <p>Defaults for new workspaces; workspaces with "Inherit global execution policy" enabled follow this policy live.</p>
      </div>
    </div>
    <div class="ui-stack">
      <SelectField
        :model-value="runtime.permissionMode"
        label="Default Permission Mode"
        :options="PERMISSION_OPTIONS"
        @update:model-value="emit('update-runtime', { permissionMode: $event })"
      />
      <p class="text-xs leading-5 text-[var(--ui-text-secondary)]">Executes trusted commands via native processes on the target device, scoped to authorized workspaces. Host-wide shell access is not enabled in this version.</p>
      <div
        v-if="runtime.permissionMode === 'dangerous'"
        class="ui-banner ui-banner--warning text-xs leading-5"
      >
        Full-command mode does not require an allowlist; executables must still exist in PATH or valid workspace paths. It does not authorize directories outside the workspace or shell composition syntax.
      </div>
      <details class="ui-disclosure" :open="advancedOpen" @toggle="advancedOpen = ($event.target as HTMLDetailsElement).open">
        <summary>{{ 'Advanced Command Settings (Allowlist & PATH)' }}</summary>
        <div class="ui-disclosure-body space-y-3">
      <TextAreaField
        v-if="runtime.permissionMode !== 'dangerous'"
        :model-value="runtime.allowedCommands"
        label="Default Allowed System Commands (comma-separated)"
        :rows="4"
        placeholder="git,npm,pnpm,node,cargo,python3,..."
        @update:model-value="emit('update-runtime', { allowedCommands: $event })"
      />
      <TextAreaField
        :model-value="runtime.executablePaths"
        label="Default Executable Paths (PATH, one directory per line)"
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
