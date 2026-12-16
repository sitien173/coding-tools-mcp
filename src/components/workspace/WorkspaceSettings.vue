<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderInput, ShieldAlert, Trash2 } from "@lucide/vue";
import BaseButton from "../ui/BaseButton.vue";
import ConfirmDialog from "../ui/ConfirmDialog.vue";
import GlassCard from "../ui/GlassCard.vue";
import TextField from "../ui/TextField.vue";
import ToggleSwitch from "../ui/ToggleSwitch.vue";
import ChatGptSessionPrompt from "./ChatGptSessionPrompt.vue";
import SaveBar from "../ui/SaveBar.vue";
import { useUnsavedChanges } from "$lib/unsaved-changes";
import { showToast } from "$lib/stores/toast";
import type { WorkspaceProfile } from "$lib/types";

const props = defineProps<{
  profile: WorkspaceProfile;
  onSave: (draft: { name: string; path: string; allowHighRiskWrites: boolean }) => Promise<void>;
}>();
defineEmits<{ delete: [] }>();

const draft = reactive({
  name: props.profile.name,
  path: props.profile.path,
  allowHighRiskWrites: props.profile.runtime.allow_high_risk_writes ?? false,
});
const saving = ref(false);
const highRiskConfirmOpen = ref(false);
const saveError = ref("");

watch(
  () => [props.profile.name, props.profile.path, props.profile.runtime.allow_high_risk_writes] as const,
  ([name, path, allowHighRiskWrites]) => {
    if (dirty.value && !saving.value) return;
    draft.name = name;
    draft.path = path;
    draft.allowHighRiskWrites = allowHighRiskWrites ?? false;
  },
);

const infoDirty = computed(() => draft.name.trim() !== props.profile.name || draft.path !== props.profile.path);
const securityDirty = computed(() => draft.allowHighRiskWrites !== (props.profile.runtime.allow_high_risk_writes ?? false));
const dirty = computed(() => infoDirty.value || securityDirty.value);
const enablingHighRiskWrites = computed(() => draft.allowHighRiskWrites && !(props.profile.runtime.allow_high_risk_writes ?? false));

async function choosePath() {
  try {
    const result = await open({ directory: true, multiple: false, defaultPath: draft.path });
    if (result && !Array.isArray(result)) draft.path = result;
  } catch (error) {
    showToast(String(error), { title: "Failed to select directory", kind: "error" });
  }
}

async function save() {
  if (saving.value || !dirty.value) return false;
  const name = draft.name.trim();
  if (!name) {
    saveError.value = "Workspace name cannot be empty";
    return false;
  }
  if (!draft.path.trim()) {
    saveError.value = "Please select a project directory";
    return false;
  }
  saveError.value = "";
  saving.value = true;
  try {
    await props.onSave({ name, path: draft.path, allowHighRiskWrites: draft.allowHighRiskWrites });
    draft.name = name;
    highRiskConfirmOpen.value = false;
    showToast("Workspace settings saved", { kind: "success" });
    return true;
  } catch (error) {
    saveError.value = String(error);
    highRiskConfirmOpen.value = false;
    return false;
  } finally {
    saving.value = false;
  }
}

function requestSave() {
  if (saving.value || !dirty.value) return;
  if (enablingHighRiskWrites.value) {
    highRiskConfirmOpen.value = true;
    return;
  }
  void save();
}

useUnsavedChanges(() => "Workspace Info & Repository Protection", dirty, async () => {
  if (enablingHighRiskWrites.value) {
    throw new Error("Cancel leaving and confirm enabling high-risk file writes in Workspace Settings before saving.");
  }
  return save();
});
</script>

<template>
  <div class="ui-stack animate-fade-in-up">
    <GlassCard>
      <ChatGptSessionPrompt />
    </GlassCard>

    <GlassCard>
      <div class="ui-section-heading">
        <div>
          <h2>{{ 'Basic Info & Repository Protection' }}</h2>
          <p>Workspace display name, local path, and write gates for protected configuration files.</p>
        </div>
      </div>

      <div class="space-y-4">
        <div class="ui-two-col items-end">
          <TextField
            v-model="draft.name"
            label="Workspace Display Name"
            :disabled="saving"
            :error="saveError && !draft.name.trim() ? saveError : undefined"
          />
          <div class="flex items-end gap-2">
            <div class="min-w-0 flex-1">
              <TextField v-model="draft.path" label="Local Project Root Directory" :disabled="saving" />
            </div>
            <BaseButton class="mb-0.5" :disabled="saving" variant="secondary" @click="choosePath">
              <FolderInput :size="14" /> Browse…
            </BaseButton>
          </div>
        </div>

        <div class="ui-inset p-4">
          <div class="mb-2 flex items-center gap-1.5 text-xs font-semibold text-[var(--ui-warning)]">
            <ShieldAlert :size="14" /> Critical Config File Protection Policy
          </div>
          <ToggleSwitch
            v-model="draft.allowHighRiskWrites"
            :disabled="saving"
            label="Allow AI to Modify High-Risk Repository Files"
            description="Allows patches to modify protected files such as .github/**, dependency manifests/lockfiles, build configs, and README/LICENSE; deleting high-risk files still requires confirmation, and .git/** is never writable."
          />
        </div>

        <SaveBar :dirty="dirty" :busy="saving" :error="saveError" @save="requestSave" />
      </div>
    </GlassCard>

    <GlassCard class="border-[color-mix(in_srgb,var(--ui-danger)_24%,var(--ui-line))]">
      <div class="flex flex-wrap items-center justify-between gap-4">
        <div class="flex min-w-0 items-center gap-3.5">
          <div class="grid h-10 w-10 shrink-0 place-items-center rounded-full bg-[var(--ui-danger-soft)] text-[var(--ui-danger)]">
            <Trash2 :size="17" />
          </div>
          <div class="min-w-0">
            <h2 class="text-base font-semibold">Remove Workspace</h2>
            <p class="mt-0.5 text-xs leading-5 text-[var(--ui-text-secondary)]">Removes this workspace only from the Coding Tools MCP registry; source code and Git history on disk stay untouched.</p>
          </div>
        </div>
        <BaseButton variant="danger" size="sm" @click="$emit('delete')">
          <Trash2 :size="14" /> Remove Workspace
        </BaseButton>
      </div>
    </GlassCard>

    <ConfirmDialog
      :open="highRiskConfirmOpen"
      title="Enable High-Risk File Writes"
      message="Allow AI to modify high-risk repository files in this workspace?"
      detail="When enabled, patches can modify protected files such as .github/**, dependency manifests/lockfiles, build configs, and README/LICENSE; deleting high-risk files still requires explicit confirmation, and .git/** remains non-writable."
      confirm-text="Confirm Enable"
      severity="danger"
      :busy="saving"
      @confirm="save"
      @cancel="highRiskConfirmOpen = false"
    />
  </div>
</template>
