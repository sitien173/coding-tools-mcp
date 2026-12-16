<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from "vue";
import { ChevronDown, ChevronRight } from "@lucide/vue";
import AgentContextPicker from "$src/components/settings/AgentContextPicker.vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import SaveBar from "../ui/SaveBar.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import TextAreaField from "$src/components/ui/TextAreaField.vue";
import TextField from "$src/components/ui/TextField.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import { AGENT_SOURCE_OPTIONS, isSourceRestricted, toggleSource } from "$lib/agent-context";
import { scanAgentContext, type AgentContextSnapshotDto } from "$lib/api/agent-context";
import { showToast } from "$lib/stores/toast";
import { useUnsavedChanges } from "$lib/unsaved-changes";
import type { RuntimePolicyDraft } from "$lib/workspace-page";

const toolOptions = computed(() => [
  { value: "compact", label: "Compact Dev (Recommended)" },
  { value: "core", label: "Compatible Core" },
  { value: "advanced", label: "Full Tools" },
  { value: "read-only", label: "Read-Only Tools" },
  { value: "compat-readonly-all", label: "Compatible Read-Only" },
]);

const permissionOptions = computed(() => [
  { value: "trusted", label: "Trusted Commands (Recommended)" },
  { value: "safe", label: "Restricted Safe" },
  { value: "dangerous", label: "Full Command Access (Workspace)" },
]);

function clonePolicyDraft(source: RuntimePolicyDraft): RuntimePolicyDraft {
  return {
    ...source,
    instructionSources: [...source.instructionSources],
    skillSources: [...source.skillSources],
    disabledInstructionIds: [...source.disabledInstructionIds],
    disabledSkillIds: [...source.disabledSkillIds],
  };
}

function sameStringArray(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((item, index) => item === b[index]);
}

function isRuntimePolicyEqual(a: RuntimePolicyDraft, b: RuntimePolicyDraft): boolean {
  return (
    a.toolProfile === b.toolProfile &&
    a.permissionMode === b.permissionMode &&
    a.inheritGlobalExecutionPolicy === b.inheritGlobalExecutionPolicy &&
    a.allowedCommands === b.allowedCommands &&
    a.executablePaths === b.executablePaths &&
    a.aiInstructions === b.aiInstructions &&
    a.customInstructionPaths === b.customInstructionPaths &&
    a.customSkillPaths === b.customSkillPaths &&
    a.workspaceLocalEntries === b.workspaceLocalEntries &&
    a.workspaceScriptExtensions === b.workspaceScriptExtensions &&
    sameStringArray(a.instructionSources, b.instructionSources) &&
    sameStringArray(a.skillSources, b.skillSources) &&
    sameStringArray(a.disabledInstructionIds, b.disabledInstructionIds) &&
    sameStringArray(a.disabledSkillIds, b.disabledSkillIds)
  );
}

const props = withDefaults(
  defineProps<{
    workspaceId: string;
    model: RuntimePolicyDraft;
    section?: "all" | "policy" | "context";
    onSave: (draft: RuntimePolicyDraft) => Promise<void>;
  }>(),
  { section: "all" },
);

const draft = reactive<RuntimePolicyDraft>(clonePolicyDraft(props.model));
const baseline = ref<RuntimePolicyDraft>(clonePolicyDraft(props.model));
const saving = ref(false);
const scanning = ref(false);
const scanResult = ref<AgentContextSnapshotDto | null>(null);
const scanError = ref("");
const saveError = ref("");
const showAdvancedSources = ref(false);
const showAdvancedExecution = ref(false);
let persistPromise: Promise<boolean> | null = null;

function syncModel() {
  const next = clonePolicyDraft(props.model);
  Object.assign(draft, next);
  baseline.value = clonePolicyDraft(next);
}

const dirty = computed(() => !isRuntimePolicyEqual(draft, baseline.value));
const showsContext = computed(() => props.section === "all" || props.section === "context");
const hasRestrictedSources = computed(
  () => isSourceRestricted(draft.instructionSources) || isSourceRestricted(draft.skillSources),
);
const sourcePathsDirty = computed(
  () =>
    draft.customInstructionPaths !== baseline.value.customInstructionPaths ||
    draft.customSkillPaths !== baseline.value.customSkillPaths ||
    !sameStringArray(draft.instructionSources, baseline.value.instructionSources) ||
    !sameStringArray(draft.skillSources, baseline.value.skillSources),
);

watch(
  () => props.model,
  () => {
    if (!dirty.value) syncModel();
  },
);

watch(
  () => [props.workspaceId, props.section],
  () => {
    if (showsContext.value) {
      void scan();
    }
  },
);

function toggleInstruction(value: string, checked: boolean) {
  draft.instructionSources = toggleSource(draft.instructionSources, value, checked);
}

function toggleSkill(value: string, checked: boolean) {
  draft.skillSources = toggleSource(draft.skillSources, value, checked);
}

function resetSourcesToInherit() {
  draft.instructionSources = [];
  draft.skillSources = [];
}

function normalizedDraft(): RuntimePolicyDraft {
  return {
    ...draft,
    allowedCommands: draft.allowedCommands.trim(),
    executablePaths: draft.executablePaths.trim(),
    aiInstructions: draft.aiInstructions.trim(),
    customInstructionPaths: draft.customInstructionPaths.trim(),
    customSkillPaths: draft.customSkillPaths.trim(),
    workspaceScriptExtensions: draft.workspaceScriptExtensions.trim(),
    instructionSources: [...draft.instructionSources],
    skillSources: [...draft.skillSources],
    disabledInstructionIds: [...draft.disabledInstructionIds],
    disabledSkillIds: [...draft.disabledSkillIds],
  };
}

async function persist() {
  if (persistPromise) {
    await persistPromise;
    if (!dirty.value) return false;
  }
  if (!dirty.value) return false;
  saving.value = true;
  const run = (async () => {
    let savedAny = false;
    while (dirty.value) {
      const payload = normalizedDraft();
      const shouldRescan = showsContext.value && sourcePathsDirty.value;
      await props.onSave(payload);
      savedAny = true;
      const unchangedDuringSave = isRuntimePolicyEqual(normalizedDraft(), payload);
      baseline.value = clonePolicyDraft(payload);
      if (unchangedDuringSave) {
        Object.assign(draft, clonePolicyDraft(payload));
      }
      if (shouldRescan) {
        void scan();
      }
      if (unchangedDuringSave) break;
    }
    return savedAny;
  })();
  persistPromise = run;
  try {
    return await run;
  } finally {
    if (persistPromise === run) {
      persistPromise = null;
    }
    saving.value = false;
  }
}

async function save() {
  saveError.value = "";
  try {
    if (await persist()) {
      showToast("Workspace execution policy saved; takes effect from the next tool call.", { kind: "success" });
    }
    return true;
  } catch (error) {
    saveError.value = String(error);
    return false;
  }
}

async function scan() {
  if (scanning.value) return;
  if (sourcePathsDirty.value) {
    scanError.value = "Source directories or custom paths changed; save the policy before rescanning.";
    return;
  }
  scanning.value = true;
  scanError.value = "";
  try {
    scanResult.value = await scanAgentContext(props.workspaceId);
  } catch (error) {
    scanError.value = String(error);
  } finally {
    scanning.value = false;
  }
}

onMounted(() => {
  if (showsContext.value) {
    void scan();
  }
});

useUnsavedChanges(() => "Workspace Execution Policy", dirty, save);
</script>

<template>
  <fieldset :disabled="saving">
    <form class="grid gap-4" @submit.prevent="save">
      <!-- Permissions, command allowlist, and local script entrypoints -->
      <template v-if="section === 'all' || section === 'policy'">
        <div class="ui-inset p-3.5">
          <ToggleSwitch
            v-model="draft.inheritGlobalExecutionPolicy"
            label="Inherit Global Execution Policy"
            description='Use the global permission mode and allowlist in "App Settings → Default Permissions & Command Allowlist"; disable to override for this workspace.'
          />
        </div>
        <div class="runtime-two-col">
          <SelectField
            v-model="draft.permissionMode"
            label="Permission Mode"
            :options="permissionOptions"
            :disabled="draft.inheritGlobalExecutionPolicy"
            :hint="draft.inheritGlobalExecutionPolicy ? 'Currently controlled by the global execution policy.' : undefined"
          />
        </div>
        <div
          v-if="!draft.inheritGlobalExecutionPolicy && draft.permissionMode === 'dangerous'"
          class="ui-banner ui-banner--warning text-xs leading-5"
        >
          Full command access requires no allowlist; executables must still exist in PATH or valid workspace entrypoints. This mode does not authorize directories outside the workspace or shell composition syntax.
        </div>
        <button type="button" class="ui-list-action" :aria-expanded="showAdvancedExecution" @click="showAdvancedExecution = !showAdvancedExecution">
          <span>{{ showAdvancedExecution ? 'Hide Advanced Execution Settings' : 'Advanced Execution Settings (Tools, Commands, PATH)' }}</span>
          <ChevronDown v-if="showAdvancedExecution" :size="15" /><ChevronRight v-else :size="15" />
        </button>
        <div v-show="showAdvancedExecution" class="space-y-4">
        <SelectField v-model="draft.toolProfile" label="Tool Profile" :options="toolOptions" />
        <TextField
          v-if="draft.inheritGlobalExecutionPolicy || draft.permissionMode !== 'dangerous'"
          v-model="draft.allowedCommands"
          label="Allowed System Commands (comma-separated)"
          placeholder="python,git,gh,aws,cargo,..."
          :disabled="draft.inheritGlobalExecutionPolicy"
          :hint="draft.inheritGlobalExecutionPolicy ? 'Currently inheriting the global command allowlist.' : undefined"
        />
        <TextAreaField
          v-model="draft.executablePaths"
          label="Extra Executable PATH (one directory per line)"
          :rows="4"
          mono
          placeholder="/opt/homebrew/bin&#10;/usr/local/bin&#10;~/.cargo/bin"
          hint="Workspace PATH takes precedence over global PATH, then falls back to system PATH; command allowlists are only needed in restricted permission modes."
        />
        <div class="ui-inset p-3.5">
          <ToggleSwitch
            v-model="draft.workspaceLocalEntries"
            label="Allow Local Script Entrypoints in Workspace"
            description="Allow direct execution of repository build scripts and local tools via project-relative paths."
          />
        </div>
        <TextField
          v-model="draft.workspaceScriptExtensions"
          label="Local Script Extensions (comma-separated)"
          placeholder=".exe,.bat,.cmd,.ps1"
          :disabled="!draft.workspaceLocalEntries"
        />
        </div>
      </template>

      <!-- AI instructions and Skills checkboxes -->
      <template v-if="section === 'all' || section === 'context'">
        <TextAreaField
          v-model="draft.aiInstructions"
          label="Workspace-Specific AI Instructions"
          :rows="4"
          placeholder="e.g., Follow Clean Code when editing; run tests before submitting for review."
        />

        <p v-if="scanError" class="text-xs text-[var(--ui-danger)]">{{ scanError }}</p>

        <AgentContextPicker
          :instructions="scanResult?.instructions ?? []"
          :skills="scanResult?.skills ?? []"
          :disabled-instruction-ids="draft.disabledInstructionIds"
          :disabled-skill-ids="draft.disabledSkillIds"
          :globally-disabled-instruction-ids="scanResult?.globallyDisabledInstructionIds ?? []"
          :globally-disabled-skill-ids="scanResult?.globallyDisabledSkillIds ?? []"
          :scanning="scanning"
          :has-scanned="scanResult !== null"
          empty-hint="No Skills or Agents instructions found in this workspace or global directories; add custom paths under advanced options below."
          @update:disabled-instruction-ids="draft.disabledInstructionIds = $event"
          @update:disabled-skill-ids="draft.disabledSkillIds = $event"
          @rescan="scan"
        />

        <!-- Advanced options: collapsed by default to hide harness list and custom paths -->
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
              <span>{{ 'Advanced: Workspace Source Filtering & Custom Paths' }}</span>
            </button>

            <div v-if="hasRestrictedSources" class="flex items-center gap-2">
              <span class="rounded-full border border-amber-500/25 bg-amber-500/10 px-2 py-0.5 text-[10px] font-medium text-amber-700 dark:text-amber-300">
                Source filter overridden
              </span>
              <BaseButton variant="ghost" size="sm" @click="resetSourcesToInherit">
                Restore Global Inheritance
              </BaseButton>
            </div>
          </div>

          <div v-if="showAdvancedSources" class="space-y-4 border-t border-[var(--ui-line)] p-4">
            <p class="text-xs leading-5 text-[var(--ui-text-muted)]">
              Inherits global sources automatically when unchecked; adjust here to specify custom directories or client sources for this repository.
            </p>

            <div class="runtime-two-col">
              <TextAreaField
                v-model="draft.customInstructionPaths"
                label="Custom Instructions Files"
                mono
                placeholder="docs/AI_RULES.md"
              />
              <TextAreaField
                v-model="draft.customSkillPaths"
                label="Custom Skills Root Directories"
                mono
                placeholder=".my-agent/skills"
              />
            </div>

            <div class="runtime-two-col border-t border-[var(--ui-line)] pt-3">
              <div>
                <p class="mb-2 text-xs font-semibold tracking-wider text-[var(--ui-text-muted)]">Instruction Sources</p>
                <label
                  v-for="option in AGENT_SOURCE_OPTIONS"
                  :key="option.value"
                  class="mb-2 flex cursor-pointer gap-2.5 rounded-2xl border border-[var(--ui-line)] bg-[var(--ui-surface)] p-2.5"
                >
                  <input
                    type="checkbox"
                    :checked="draft.instructionSources.includes(option.value)"
                    @change="toggleInstruction(option.value, ($event.target as HTMLInputElement).checked)"
                  />
                  <span>
                    <strong class="block text-xs">{{ option.label }}</strong>
                    <small class="text-xs text-[var(--ui-text-muted)]">{{ option.detail }}</small>
                  </span>
                </label>
              </div>
              <div>
                <p class="mb-2 text-xs font-semibold tracking-wider text-[var(--ui-text-muted)]">Skill Sources</p>
                <label
                  v-for="option in AGENT_SOURCE_OPTIONS"
                  :key="option.value"
                  class="mb-2 flex cursor-pointer gap-2.5 rounded-2xl border border-[var(--ui-line)] bg-[var(--ui-surface)] p-2.5"
                >
                  <input
                    type="checkbox"
                    :checked="draft.skillSources.includes(option.value)"
                    @change="toggleSkill(option.value, ($event.target as HTMLInputElement).checked)"
                  />
                  <span>
                    <strong class="block text-xs">{{ option.label }}</strong>
                    <small class="text-xs text-[var(--ui-text-muted)]">{{ option.detail }}</small>
                  </span>
                </label>
              </div>
            </div>
          </div>
        </div>
      </template>

      <SaveBar :dirty="dirty" :busy="saving" :error="saveError" label="Save Policy" @save="save" />
    </form>
  </fieldset>
</template>

<style scoped>
.runtime-two-col {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.75rem;
  min-width: 0;
}

@container workspace-page (max-width: 700px) {
  .runtime-two-col {
    grid-template-columns: 1fr;
  }
}
</style>
