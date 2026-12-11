<script setup lang="ts">
import { computed, ref, watch } from "vue";
import GlassCard from "../ui/GlassCard.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";
import SaveBar from "../ui/SaveBar.vue";
import WorkspaceSettings from "./WorkspaceSettings.vue";
import RuntimePolicyPanel from "./RuntimePolicyPanel.vue";
import { t } from "$lib/i18n";
import { useUnsavedChanges } from "$lib/unsaved-changes";
import type { WorkspaceProfile } from "$lib/types";
import type { RuntimePolicyDraft } from "$lib/workspace-page";

const props = withDefaults(
  defineProps<{
    workspaceId: string;
    profile: WorkspaceProfile;
    panel?: "project" | "policy" | "context";
    onSave: (draft: { name: string; path: string; allowHighRiskWrites: boolean }) => Promise<void>;
    onSavePolicy: (draft: RuntimePolicyDraft) => Promise<void>;
    onSaveHistory: (recording: boolean, sessions: number[]) => Promise<void>;
  }>(),
  { panel: "project" },
);

defineEmits<{
  delete: [];
}>();

const recording = ref(props.profile.runtime.history_recording !== false);
const busy = ref(false);
const error = ref("");
const dirty = computed(() => recording.value !== (props.profile.runtime.history_recording !== false));

watch(
  () => props.profile.runtime.history_recording,
  (value) => {
    if (!dirty.value) recording.value = value !== false;
  },
);

const policy = computed<RuntimePolicyDraft>(() => ({
  toolProfile: props.profile.runtime.tool_profile,
  permissionMode: props.profile.runtime.permission_mode,
  inheritGlobalExecutionPolicy: props.profile.runtime.inherit_global_execution_policy ?? false,
  allowedCommands: props.profile.runtime.allowed_commands ?? "",
  executablePaths: props.profile.runtime.executable_paths ?? "",
  aiInstructions: props.profile.runtime.ai_instructions ?? "",
  instructionSources: props.profile.runtime.instruction_sources ?? [],
  skillSources: props.profile.runtime.skill_sources ?? [],
  customInstructionPaths: props.profile.runtime.custom_instruction_paths ?? "",
  customSkillPaths: props.profile.runtime.custom_skill_paths ?? "",
  disabledInstructionIds: props.profile.runtime.disabled_instruction_ids ?? [],
  disabledSkillIds: props.profile.runtime.disabled_skill_ids ?? [],
  workspaceLocalEntries: props.profile.runtime.workspace_local_entries ?? true,
  workspaceScriptExtensions: props.profile.runtime.workspace_script_extensions ?? ".exe,.bat,.cmd,.ps1",
}));

async function save() {
  if (busy.value) return false;
  busy.value = true;
  error.value = "";
  try {
    await props.onSaveHistory(recording.value, [...(props.profile.runtime.history_context_sessions ?? [])]);
    return true;
  } catch (e) {
    error.value = String(e);
    return false;
  } finally {
    busy.value = false;
  }
}

useUnsavedChanges(() => t("workspace.configuration.unsavedLabel"), dirty, save);
</script>

<template>
  <div class="ui-stack animate-fade-in-up">
    <!-- Subpage 1: Project info, repository protection, and starter prompt -->
    <WorkspaceSettings
      v-if="panel === 'project'"
      :profile="profile"
      :on-save="onSave"
      @delete="$emit('delete')"
    />

    <!-- Subpage 2: Execution permissions and command allowlist -->
    <GlassCard v-else-if="panel === 'policy'">
      <div class="ui-section-heading">
        <div>
          <h2>{{ t("workspace.configuration.policyTitle") }}</h2>
          <p>{{ t("workspace.configuration.policyDesc") }}</p>
        </div>
      </div>
      <RuntimePolicyPanel
        :workspace-id="workspaceId"
        :model="policy"
        section="policy"
        :on-save="onSavePolicy"
      />
    </GlassCard>

    <!-- Subpage 3: AI instructions, skill sources, and dev history recording -->
    <template v-else>
      <GlassCard>
        <div class="ui-section-heading">
          <div>
            <h2>{{ t("workspace.configuration.contextTitle") }}</h2>
            <p>{{ t("workspace.configuration.contextDesc") }}</p>
          </div>
        </div>
        <RuntimePolicyPanel
          :workspace-id="workspaceId"
          :model="policy"
          section="context"
          :on-save="onSavePolicy"
        />
      </GlassCard>

      <GlassCard>
        <div class="ui-section-heading">
          <div>
            <h2>{{ t("workspace.configuration.archiveTitle") }}</h2>
            <p>{{ t("workspace.configuration.archiveDesc") }}</p>
          </div>
        </div>
        <ToggleSwitch
          v-model="recording"
          :disabled="busy"
          :label="t('workspace.configuration.recordHistoryLabel')"
          :description="t('workspace.configuration.recordHistoryDesc')"
        />
        <SaveBar :dirty="dirty" :busy="busy" :error="error" @save="save" />
      </GlassCard>
    </template>
  </div>
</template>
