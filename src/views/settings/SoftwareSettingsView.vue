<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { Download, Package, RefreshCw, Trash2 } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import TextField from "$src/components/ui/TextField.vue";
import {
  getDownloadConfig,
  installSoftware,
  listSoftware,
  setDownloadConfig,
  uninstallSoftware,
  type DownloadConfig,
  type SoftwareStatus,
} from "$lib/api/software";
import { showToast } from "$lib/stores/toast";
import { t } from "$lib/i18n";
import { useUnsavedChanges } from "$lib/unsaved-changes";
import { isValidProxyUrl } from "$lib/validators";

const PROXY_OPTIONS = computed(() => [
  { value: "system", label: t("settings.software.proxySystem") },
  { value: "none", label: t("settings.software.proxyNone") },
  { value: "manual", label: t("settings.software.proxyManual") },
]);

const software = ref<SoftwareStatus[]>([]);
const loading = ref(true);
const installing = ref<string | null>(null);
const uninstalling = ref<string | null>(null);
const saving = ref(false);
const config = reactive<DownloadConfig>({ githubMirror: "https://gh-proxy.com", proxyMode: "system", proxyUrl: "" });
const baseline = ref<DownloadConfig | null>(null);
const error = ref("");
const loadError = ref("");

const dirty = computed(
  () =>
    baseline.value !== null &&
    (config.githubMirror !== baseline.value.githubMirror ||
      config.proxyMode !== baseline.value.proxyMode ||
      config.proxyUrl !== baseline.value.proxyUrl),
);

async function refresh() {
  loading.value = true;
  loadError.value = "";
  try {
    const [nextSoftware, nextConfig] = await Promise.all([listSoftware(), getDownloadConfig()]);
    software.value = nextSoftware;
    if (!dirty.value) {
      Object.assign(config, nextConfig);
      baseline.value = { ...config };
    }
  } catch (e) {
    loadError.value = String(e);
  } finally {
    loading.value = false;
  }
}

async function install(kind: string) {
  if (installing.value || uninstalling.value) return;
  installing.value = kind;
  try {
    await installSoftware(kind);
    await refresh();
    showToast(t("settings.software.installedToast"), { kind: "success" });
  } catch (err) {
    showToast(String(err), { title: t("settings.software.installFailed"), kind: "error" });
  } finally {
    installing.value = null;
  }
}

async function uninstall(kind: string) {
  if (installing.value || uninstalling.value) return;
  uninstalling.value = kind;
  try {
    await uninstallSoftware(kind);
    await refresh();
    showToast(t("settings.software.uninstalledToast"), { kind: "success" });
  } catch (err) {
    showToast(String(err), { title: t("settings.software.uninstallFailed"), kind: "error" });
  } finally {
    uninstalling.value = null;
  }
}

async function saveConfig() {
  if (saving.value) return false;
  if (!dirty.value) return true;
  if (config.proxyMode === "manual" && !isValidProxyUrl(config.proxyUrl)) {
    error.value = t("settings.software.invalidProxyUrl");
    return false;
  }
  const trimmedMirror = config.githubMirror.trim();
  if (trimmedMirror && !/^https?:\/\//.test(trimmedMirror)) {
    error.value = t("settings.software.invalidMirrorUrl");
    return false;
  }
  error.value = "";
  saving.value = true;
  try {
    const nextConfig = { ...config, githubMirror: trimmedMirror, proxyUrl: config.proxyUrl.trim() };
    await setDownloadConfig(nextConfig);
    Object.assign(config, nextConfig);
    baseline.value = { ...nextConfig };
    showToast(t("settings.software.saved"), { kind: "success" });
    return true;
  } catch (e) {
    error.value = String(e);
    return false;
  } finally {
    saving.value = false;
  }
}

useUnsavedChanges(() => t("settings.software.unsavedLabel"), dirty, saveConfig);
onMounted(() => void refresh());
</script>

<template>
  <div id="settings-software" class="ui-stack">
    <div v-if="loadError" class="ui-banner ui-banner--warning" role="alert">
      <span>{{ loadError }}</span>
      <BaseButton variant="secondary" @click="refresh">{{ t("common.retry") }}</BaseButton>
    </div>
    <div class="grid gap-4 animate-fade-in-up">
      <GlassCard>
        <div class="mb-4 flex items-center justify-between">
          <div>
            <h2 class="text-base font-semibold">{{ t("settings.software.clientsTitle") }}</h2>
            <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("settings.software.clientsDesc") }}</p>
          </div>
          <BaseButton variant="ghost" size="sm" :busy="loading" @click="refresh">
            <RefreshCw v-if="!loading" :size="13" />{{ t("common.refresh") }}
          </BaseButton>
        </div>
        <div class="software-grid">
          <div v-for="item in software" :key="item.kind" class="ui-inset flex items-center gap-3 p-3.5">
            <div class="grid h-10 w-10 place-items-center rounded-[var(--ui-radius-row)] bg-[var(--ui-surface-raised)] text-[var(--ui-text-secondary)]">
              <Package :size="18" />
            </div>
            <div class="min-w-0 flex-1">
              <p class="text-sm font-medium">{{ item.name }}</p>
              <p class="mt-1 truncate font-mono text-xs text-[var(--ui-text-muted)]">
                {{ item.installed ? item.path : t("settings.software.notInstalled") }} · {{ item.managed ? t("settings.software.managed") : t("settings.software.systemInstalled") }}
              </p>
            </div>
            <BaseButton v-if="!item.installed" size="sm" :busy="installing === item.kind" @click="install(item.kind)">
              <Download v-if="installing !== item.kind" :size="12" />{{ t("settings.software.install") }}
            </BaseButton>
            <BaseButton v-else-if="item.managed" variant="danger" size="sm" :busy="uninstalling === item.kind" @click="uninstall(item.kind)">
              <Trash2 v-if="uninstalling !== item.kind" :size="12" />{{ t("settings.software.uninstall") }}
            </BaseButton>
            <span v-else class="text-xs text-[var(--ui-text-muted)]">{{ t("settings.software.systemInstalled") }}</span>
          </div>
          <p v-if="!loading && software.length === 0" class="col-span-full py-6 text-center text-xs text-[var(--ui-text-muted)]">
            {{ t("settings.software.empty") }}
          </p>
        </div>
      </GlassCard>

      <GlassCard>
        <div class="mb-4">
          <h2 class="text-base font-semibold">{{ t("settings.software.downloadTitle") }}</h2>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("settings.software.downloadDesc") }}</p>
        </div>
        <fieldset :disabled="saving || loading || !!loadError" class="grid gap-3">
          <TextField v-model="config.githubMirror" :label="t('settings.software.mirrorLabel')" placeholder="https://gh-proxy.com" :hint="t('settings.software.mirrorHint')" />
          <SelectField v-model="config.proxyMode" :label="t('settings.software.proxyModeLabel')" :options="PROXY_OPTIONS" />
          <TextField v-if="config.proxyMode === 'manual'" v-model="config.proxyUrl" :label="t('settings.software.proxyUrlLabel')" placeholder="http://127.0.0.1:7890" />
          <SaveBar :dirty="dirty" :busy="saving" :error="error" @save="saveConfig" />
        </fieldset>
      </GlassCard>
    </div>
  </div>
</template>

<style scoped>
.software-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: .5rem;
  min-width: 0;
}

@container app-main (max-width: 720px) {
  .software-grid {
    grid-template-columns: 1fr;
  }
}
</style>
