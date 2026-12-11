<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { Edit3, RadioTower, Trash2 } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import ConfirmDialog from "$src/components/ui/ConfirmDialog.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import TextField from "$src/components/ui/TextField.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import {
  deleteFrpProfile,
  listFrpProfiles,
  saveFrpProfile,
  type FrpProfileDto,
} from "$lib/api/settings";
import { showToast } from "$lib/stores/toast";
import { t } from "$lib/i18n";
import { useUnsavedChanges } from "$lib/unsaved-changes";
import { isValidPort } from "$lib/validators";

const DEFAULT_FRP_PORT = 7000;

interface FrpFormSnapshot {
  name: string;
  server: string;
  serverPort: number;
  tlsEnable: boolean;
  token: string;
}

const profiles = ref<FrpProfileDto[]>([]);
const loading = ref(true);
const saving = ref(false);
const editingId = ref<string | null>(null);
const name = ref("");
const server = ref("");
const serverPort = ref(DEFAULT_FRP_PORT);
const tlsEnable = ref(false);
const token = ref("");
const pendingDelete = ref<FrpProfileDto | null>(null);
const deleteBusy = ref(false);
const error = ref("");
const loadError = ref("");

const baseline = ref<FrpFormSnapshot>({
  name: "",
  server: "",
  serverPort: DEFAULT_FRP_PORT,
  tlsEnable: false,
  token: "",
});

const dirty = computed(
  () =>
    name.value !== baseline.value.name ||
    server.value !== baseline.value.server ||
    serverPort.value !== baseline.value.serverPort ||
    tlsEnable.value !== baseline.value.tlsEnable ||
    token.value !== baseline.value.token,
);

function syncBaseline() {
  baseline.value = {
    name: name.value,
    server: server.value,
    serverPort: serverPort.value,
    tlsEnable: tlsEnable.value,
    token: token.value,
  };
}

async function refresh() {
  loading.value = true;
  loadError.value = "";
  try {
    profiles.value = await listFrpProfiles();
  } catch (e) {
    loadError.value = String(e);
  } finally {
    loading.value = false;
  }
}

function resetForm() {
  editingId.value = null;
  name.value = "";
  server.value = "";
  serverPort.value = DEFAULT_FRP_PORT;
  tlsEnable.value = false;
  token.value = "";
  syncBaseline();
  error.value = "";
}

function edit(profile: FrpProfileDto) {
  if (dirty.value || saving.value) return;
  editingId.value = profile.id;
  name.value = profile.name;
  server.value = profile.server;
  serverPort.value = profile.serverPort;
  tlsEnable.value = !!profile.tlsEnable;
  token.value = "";
  syncBaseline();
  error.value = "";
}

async function save() {
  if (!name.value.trim() || !server.value.trim()) {
    error.value = t("settings.frp.missingRequired");
    return false;
  }
  if (!isValidPort(serverPort.value)) {
    error.value = t("settings.frp.invalidPort");
    return false;
  }
  if (saving.value) return false;
  error.value = "";
  saving.value = true;
  try {
    await saveFrpProfile(
      {
        id: editingId.value ?? "",
        name: name.value.trim(),
        server: server.value.trim(),
        serverPort: Number(serverPort.value),
        tlsEnable: tlsEnable.value,
      },
      token.value.trim() || undefined,
    );
    resetForm();
    await refresh();
    showToast(t("settings.frp.saved"), { kind: "success" });
    return true;
  } catch (e) {
    error.value = String(e);
    return false;
  } finally {
    saving.value = false;
  }
}

async function remove() {
  if (!pendingDelete.value || deleteBusy.value) return;
  deleteBusy.value = true;
  try {
    await deleteFrpProfile(pendingDelete.value.id);
    if (editingId.value === pendingDelete.value.id) resetForm();
    pendingDelete.value = null;
    await refresh();
    showToast(t("settings.frp.deleted"), { kind: "success" });
  } catch (err) {
    showToast(String(err), { title: t("settings.frp.deleteFailed"), kind: "error" });
  } finally {
    deleteBusy.value = false;
  }
}

useUnsavedChanges(() => t("settings.frp.unsavedLabel"), dirty, save);
onMounted(() => void refresh());
</script>

<template>
  <div class="ui-stack">
    <div class="frp-settings-grid animate-fade-in-up">
      <GlassCard>
        <div class="mb-5 flex items-center gap-3">
          <div class="grid h-10 w-10 place-items-center rounded-[var(--ui-radius-row)] bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
            <RadioTower :size="18" />
          </div>
          <div>
            <h2 class="text-base font-semibold">{{ editingId ? t("settings.frp.editTitle") : t("settings.frp.createTitle") }}</h2>
            <p class="mt-0.5 text-xs text-[var(--ui-text-muted)]">{{ t("settings.frp.formSubtitle") }}</p>
          </div>
        </div>
        <fieldset :disabled="saving">
          <form class="grid gap-3.5" @submit.prevent="save">
            <TextField v-model="name" :label="t('settings.frp.nameLabel')" :placeholder="t('settings.frp.namePlaceholder')" />
            <TextField v-model="server" :label="t('settings.frp.serverLabel')" placeholder="frp.example.com" />
            <TextField :model-value="String(serverPort)" :label="t('settings.frp.portLabel')" type="number" @update:model-value="serverPort = Number($event)" />
            <TextField v-model="token" :label="editingId ? t('settings.frp.tokenKeepLabel') : t('settings.frp.tokenOptionalLabel')" type="password" placeholder="frp auth token" />
            <div class="ui-inset p-3">
              <ToggleSwitch
                v-model="tlsEnable"
                :label="t('settings.frp.tlsLabel')"
                :description="t('settings.frp.tlsDesc')"
              />
            </div>
            <SaveBar :dirty="dirty" :busy="saving" :error="error" :label="editingId ? t('settings.frp.updateAction') : t('settings.frp.addAction')" @save="save" />
            <BaseButton v-if="editingId || dirty" variant="ghost" :disabled="saving" @click="resetForm">
              {{ editingId ? t("settings.frp.cancelEdit") : t("settings.frp.discardDraft") }}
            </BaseButton>
          </form>
        </fieldset>
      </GlassCard>

      <GlassCard>
        <div class="mb-4">
          <h2 class="text-base font-semibold">{{ t("settings.frp.savedListTitle") }}</h2>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("settings.frp.savedListDesc") }}</p>
        </div>
        <p v-if="loading" class="py-8 text-center text-xs text-[var(--ui-text-muted)]">{{ t("common.loading") }}</p>
        <div v-else-if="loadError" class="ui-banner ui-banner--warning" role="alert">
          <span>{{ loadError }}</span>
          <BaseButton variant="secondary" @click="refresh">{{ t("common.retry") }}</BaseButton>
        </div>
        <p v-else-if="profiles.length === 0" class="py-8 text-center text-xs text-[var(--ui-text-muted)]">{{ t("settings.frp.empty") }}</p>
        <div v-else class="space-y-2">
          <div v-for="profile in profiles" :key="profile.id" class="frp-profile-row ui-inset p-3.5">
            <div class="min-w-0">
              <p class="truncate text-sm font-medium">{{ profile.name }}</p>
              <p class="mt-1 truncate font-mono text-xs text-[var(--ui-text-muted)]">
                {{ profile.server }}:{{ profile.serverPort }} · Token {{ profile.hasToken ? t("settings.frp.tokenConfigured") : t("settings.frp.tokenUnconfigured") }}{{ profile.tlsEnable ? " · TLS" : "" }}
              </p>
            </div>
            <div class="flex gap-1">
              <BaseButton variant="ghost" size="sm" :disabled="dirty || saving" @click="edit(profile)">
                <Edit3 :size="12" />{{ t("common.edit") }}
              </BaseButton>
              <BaseButton variant="danger" size="sm" :disabled="dirty || saving || deleteBusy" @click="pendingDelete = profile">
                <Trash2 :size="12" />{{ t("common.delete") }}
              </BaseButton>
            </div>
          </div>
        </div>
      </GlassCard>
    </div>
  </div>

  <ConfirmDialog
    :open="!!pendingDelete"
    :title="t('settings.frp.deleteTitle')"
    :message="pendingDelete ? t('settings.frp.deleteMessage', { name: pendingDelete.name }) : ''"
    :detail="pendingDelete ? `${pendingDelete.server}:${pendingDelete.serverPort}` : undefined"
    :confirm-text="t('settings.frp.deleteConfirm')"
    severity="danger"
    :busy="deleteBusy"
    @confirm="remove"
    @cancel="pendingDelete = null"
  />
</template>

<style scoped>
.frp-settings-grid {
  display: grid;
  grid-template-columns: minmax(300px, 420px) minmax(0, 1fr);
  gap: 1rem;
  min-width: 0;
}

.frp-profile-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: .75rem;
  min-width: 0;
}

@container app-main (max-width: 900px) {
  .frp-settings-grid {
    grid-template-columns: 1fr;
  }
}

@container app-main (max-width: 640px) {
  .frp-profile-row {
    flex-wrap: wrap;
    align-items: flex-start;
  }
}
</style>
