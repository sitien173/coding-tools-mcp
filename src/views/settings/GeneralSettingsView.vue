<script setup lang="ts">
import { computed, onMounted, reactive, ref, watch } from "vue";
import { ask } from "@tauri-apps/plugin-dialog";
import appIcon from "$src/assets/app-icon.png";
import BaseButton from "../../components/ui/BaseButton.vue";
import GlassCard from "../../components/ui/GlassCard.vue";
import SelectField from "../../components/ui/SelectField.vue";
import TextField from "../../components/ui/TextField.vue";
import ToggleSwitch from "../../components/ui/ToggleSwitch.vue";
import SaveBar from "../../components/ui/SaveBar.vue";
import SegmentedControl from "../../components/ui/SegmentedControl.vue";
import PalettePicker from "../../components/settings/PalettePicker.vue";
import GeneralContextCard from "../../components/settings/GeneralContextCard.vue";
import GeneralPermissionsCard from "../../components/settings/GeneralPermissionsCard.vue";
import GeneralProxyCard from "../../components/settings/GeneralProxyCard.vue";
import { confirmUnsavedChanges, useUnsavedChanges } from "$lib/unsaved-changes";
import { SETTINGS_NAV } from "$lib/ui-model";
import { enqueueRuntimeSettingsWrite } from "$lib/queued-writes";
import { mergeOwnedChanges } from "$lib/runtime-settings-draft";
import { checkAppUpdate, openUrl } from "$lib/api/app-info";
import { scanGlobalAgentContext, type GlobalAgentContextScanDto } from "$lib/api/agent-context";
import {
  getGlobalRuntimeSettings,
  getProxy,
  setGlobalRuntimeSettings,
  setProxy,
  type GlobalRuntimeSettingsDto,
  type ProxyConfigDto,
} from "$lib/api/settings";
import { getWebviewMemorySample } from "$lib/api/ui-memory";
import { enterCompactMode } from "$lib/api/window-chrome";
import { APP_VERSION, RELEASES_LATEST_URL, REPO_URL } from "$lib/app-meta";
import { isMacPlatform } from "$lib/platform";
import { locale, setLocale, t, type Locale } from "$lib/i18n";
import { showToast } from "$lib/stores/toast";
import { reloadUiOnly } from "$lib/ui-memory-guard";
import { isValidProxyUrl } from "$lib/validators";

const props = withDefaults(
  defineProps<{
    section?: string;
    panel?: string;
  }>(),
  { section: "general", panel: "" },
);

const AUTH_OPTIONS = computed(() => [
  { value: "oauth", label: t("settings.connection.authOauth") },
  { value: "bearer", label: "Bearer Token" },
  { value: "noauth", label: t("settings.connection.authNoauth") },
]);

const LOCALE_OPTIONS: Array<{ value: Locale; label: string }> = [
  { value: "en", label: "English" },
  { value: "zh-CN", label: "简体中文" },
];

function cloneRuntimeSettings(source: GlobalRuntimeSettingsDto): GlobalRuntimeSettingsDto {
  return {
    ...source,
    instructionSources: [...source.instructionSources],
    skillSources: [...source.skillSources],
    disabledInstructionIds: [...(source.disabledInstructionIds ?? [])],
    disabledSkillIds: [...(source.disabledSkillIds ?? [])],
  };
}

function isRuntimeFieldEqual(
  a: GlobalRuntimeSettingsDto[keyof GlobalRuntimeSettingsDto],
  b: GlobalRuntimeSettingsDto[keyof GlobalRuntimeSettingsDto],
): boolean {
  if (Array.isArray(a) && Array.isArray(b)) {
    return a.length === b.length && a.every((item, index) => item === b[index]);
  }
  return a === b;
}

const proxy = reactive<ProxyConfigDto>({ mode: "none", url: "" });
const runtime = reactive<GlobalRuntimeSettingsDto>({
  authType: "oauth",
  mcpServerName: "",
  executablePaths: "",
  permissionMode: "trusted",
  allowedCommands: "",
  aiInstructions: "",
  instructionSources: [],
  skillSources: [],
  customInstructionPaths: "",
  customSkillPaths: "",
  disabledInstructionIds: [],
  disabledSkillIds: [],
  allowLanAccess: false,
  allowLocalNoauth: true,
  restoreRuntimeStateOnLaunch: false,
  launchAtLogin: false,
  launchInLightweightMode: false,
  migrationNotice: "",
});

const loading = ref(false);
const proxySaving = ref(false);
const runtimeSaving = ref(false);
const checkingUpdate = ref(false);
const releasingUi = ref(false);
const canCompact = isMacPlatform;
const memoryHint = ref<string | null>(null);
const scan = ref<GlobalAgentContextScanDto | null>(null);
const scanning = ref(false);
const loadError = ref("");
const runtimeError = ref("");
const proxyError = ref("");
const runtimeBaseline = ref<GlobalRuntimeSettingsDto | null>(null);
const proxyBaseline = ref<ProxyConfigDto | null>(null);

const needsRuntime = computed(() => ["general", "connection", "execution"].includes(props.section));
const needsProxy = computed(() => props.section === "tools");

const owned = computed<Array<keyof GlobalRuntimeSettingsDto>>(() => {
  if (props.section === "connection") {
    return ["authType", "mcpServerName", "allowLocalNoauth", "allowLanAccess"];
  }
  if (props.section === "general") {
    return ["launchAtLogin", "launchInLightweightMode", "restoreRuntimeStateOnLaunch"];
  }
  if (props.section === "execution") {
    if (props.panel === "context") {
      return [
        "aiInstructions",
        "instructionSources",
        "skillSources",
        "customInstructionPaths",
        "customSkillPaths",
        "disabledInstructionIds",
        "disabledSkillIds",
      ];
    }
    return ["permissionMode", "allowedCommands", "executablePaths"];
  }
  return [];
});

const runtimeDirty = computed(
  () =>
    !loading.value &&
    runtimeBaseline.value !== null &&
    owned.value.some((key) => !isRuntimeFieldEqual(runtime[key], runtimeBaseline.value![key])),
);

const proxyDirty = computed(
  () =>
    !loading.value &&
    needsProxy.value &&
    proxyBaseline.value !== null &&
    (proxy.mode !== proxyBaseline.value.mode || proxy.url !== proxyBaseline.value.url),
);

const activeUnsavedDirty = computed(() => (needsProxy.value ? proxyDirty.value : runtimeDirty.value));

function patchRuntime(patch: Partial<GlobalRuntimeSettingsDto>) {
  Object.assign(runtime, patch);
}

function patchProxy(patch: Partial<ProxyConfigDto>) {
  Object.assign(proxy, patch);
}

async function ensureSectionLoaded(force = false) {
  loadError.value = "";
  const loadRuntime = needsRuntime.value && (force || runtimeBaseline.value === null);
  const loadProxy = needsProxy.value && (force || proxyBaseline.value === null);

  if (loadRuntime || loadProxy) {
    loading.value = true;
    try {
      const [nextProxy, nextRuntime] = await Promise.all([
        loadProxy ? getProxy() : Promise.resolve(null),
        loadRuntime ? getGlobalRuntimeSettings() : Promise.resolve(null),
      ]);
      if (nextProxy) {
        Object.assign(proxy, nextProxy, { mode: nextProxy.mode === "custom" ? "manual" : nextProxy.mode });
        proxyBaseline.value = { ...proxy };
      }
      if (nextRuntime) {
        Object.assign(runtime, cloneRuntimeSettings(nextRuntime));
        runtimeBaseline.value = cloneRuntimeSettings(runtime);
      }
    } catch (error) {
      loadError.value = String(error);
    } finally {
      loading.value = false;
    }
  }

  if (props.section === "execution" && props.panel === "context" && (!scan.value || force)) {
    void scanSources();
  }
  if (props.section === "about" && (!memoryHint.value || force)) {
    void refreshMemory();
  }
}

watch(
  () => [props.section, props.panel],
  () => {
    void ensureSectionLoaded(false);
  },
);

async function compactUi() {
  if (!await confirmUnsavedChanges()) return;
  try {
    await enterCompactMode();
  } catch (error) {
    showToast(String(error), { title: t("app.toast.compactFailed"), kind: "error" });
  }
}

async function scanSources() {
  scanning.value = true;
  try {
    scan.value = await scanGlobalAgentContext({
      customInstructionPaths: runtime.customInstructionPaths,
      customSkillPaths: runtime.customSkillPaths,
    });
  } catch (error) {
    showToast(String(error), { title: t("settings.general.scanContextFailed"), kind: "warning" });
  } finally {
    scanning.value = false;
  }
}

async function saveProxy() {
  if (proxySaving.value) return false;
  if (!proxyDirty.value) return true;
  proxySaving.value = true;
  proxyError.value = "";
  try {
    if (proxy.mode === "manual" && !isValidProxyUrl(proxy.url)) {
      throw new Error(t("settings.general.proxyInvalidUrl"));
    }
    await setProxy({ ...proxy });
    proxyBaseline.value = { ...proxy };
    showToast(t("settings.general.proxySaved"), { kind: "success" });
    return true;
  } catch (e) {
    proxyError.value = String(e);
    return false;
  } finally {
    proxySaving.value = false;
  }
}

async function saveRuntime() {
  if (runtimeSaving.value) return false;
  if (!runtimeDirty.value || !runtimeBaseline.value) return true;
  runtimeSaving.value = true;
  runtimeError.value = "";
  try {
    const draft = cloneRuntimeSettings(runtime);
    const baseline = runtimeBaseline.value;
    const fields = [...owned.value];
    const customPathsChanged =
      props.section === "execution" &&
      props.panel === "context" &&
      (draft.customInstructionPaths !== baseline.customInstructionPaths ||
        draft.customSkillPaths !== baseline.customSkillPaths);
    await enqueueRuntimeSettingsWrite(async () => {
      const latest = await getGlobalRuntimeSettings();
      await setGlobalRuntimeSettings(mergeOwnedChanges(latest, draft, baseline, fields));
    });
    runtimeBaseline.value = draft;
    if (customPathsChanged) {
      void scanSources();
    }
    showToast(t("settings.general.runtimeSaved"), { kind: "success" });
    return true;
  } catch (e) {
    runtimeError.value = String(e);
    return false;
  } finally {
    runtimeSaving.value = false;
  }
}

function saveActiveSection() {
  return needsProxy.value ? saveProxy() : saveRuntime();
}

useUnsavedChanges(
  () =>
    t("settings.general.unsavedLabel", {
      section: SETTINGS_NAV.find((item) => item.value === props.section)?.label ?? t("settings.general.unsavedFallback"),
    }),
  activeUnsavedDirty,
  saveActiveSection,
);

async function openRepository() {
  try {
    await openUrl(REPO_URL);
  } catch (error) {
    showToast(String(error), { title: t("settings.general.openRepoFailed"), kind: "error" });
  }
}

async function checkUpdate() {
  checkingUpdate.value = true;
  try {
    const result = await checkAppUpdate();
    if (!result.updateAvailable) {
      showToast(t("settings.general.upToDate", { version: result.currentVersion }), { kind: "success" });
      return;
    }
    const openRelease = await ask(t("settings.general.updateFoundPrompt", { tag: result.latestTag }), {
      title: t("settings.general.updateFoundTitle"),
      kind: "info",
      okLabel: t("settings.general.updateFoundOk"),
      cancelLabel: t("settings.general.updateFoundCancel"),
    });
    if (openRelease) await openUrl(result.releaseUrl || RELEASES_LATEST_URL);
  } catch (error) {
    showToast(String(error), { title: t("settings.general.checkUpdateFailed"), kind: "error" });
  } finally {
    checkingUpdate.value = false;
  }
}

async function refreshMemory() {
  try {
    const sample = await getWebviewMemorySample();
    memoryHint.value = sample.supported
      ? t("settings.general.memorySample", {
          webviewMb: Math.round(sample.webviewMb),
          count: sample.webviewProcessCount,
          mainMb: Math.round(sample.mainMb),
        })
      : t("settings.general.memoryUnsupported");
  } catch (error) {
    console.warn("[GeneralSettingsView] failed to sample webview memory:", error);
    memoryHint.value = null;
  }
}

async function releaseUi() {
  const confirmed = await ask(t("settings.general.releaseUiMessage"), {
    title: t("settings.general.releaseUiTitle"),
    kind: "info",
    okLabel: t("settings.general.releaseUiOk"),
    cancelLabel: t("common.cancel"),
  });
  if (!confirmed) return;
  releasingUi.value = true;
  try {
    await reloadUiOnly("settings-manual");
  } finally {
    releasingUi.value = false;
  }
}

onMounted(() => {
  void ensureSectionLoaded(false);
});
</script>

<template>
  <div class="ui-stack">
    <p v-if="loading" role="status" class="ui-muted">{{ t("settings.general.loading") }}</p>
    <div v-else-if="loadError" class="ui-banner ui-banner--danger" role="alert">
      <span>{{ t("settings.general.loadError", { error: loadError }) }}</span>
      <BaseButton variant="secondary" @click="ensureSectionLoaded(true)">{{ t("common.retry") }}</BaseButton>
    </div>

    <fieldset v-else :disabled="runtimeSaving || proxySaving" class="ui-stack">
      <!-- Appearance & Startup -->
      <template v-if="section === 'general'">
        <GlassCard>
          <div class="ui-section-heading">
            <div>
              <h2>{{ t("settings.general.appearanceTitle") }}</h2>
              <p>{{ t("settings.general.appearanceDesc") }}</p>
            </div>
          </div>
          <PalettePicker />
          <div class="ui-inset mt-4 flex items-center justify-between gap-4 p-4">
            <div>
              <strong class="block text-sm font-medium text-[var(--ui-text)]">{{ t("settings.general.language") }}</strong>
              <span class="mt-0.5 block text-xs text-[var(--ui-text-muted)]">{{ t("settings.general.languageHint") }}</span>
            </div>
            <SegmentedControl
              :model-value="locale"
              :items="LOCALE_OPTIONS"
              :aria-label="t('settings.general.language')"
              @update:model-value="setLocale($event as Locale)"
            />
          </div>
        </GlassCard>

        <GlassCard>
          <div class="ui-section-heading">
            <div>
              <h2>{{ t("settings.general.startupTitle") }}</h2>
              <p>{{ t("settings.general.startupDesc") }}</p>
            </div>
          </div>
          <div class="ui-stack">
            <ToggleSwitch
              v-model="runtime.launchAtLogin"
              :label="t('settings.general.launchAtLogin')"
              :description="
                canCompact
                  ? t('settings.general.launchAtLoginMacDesc')
                  : t('settings.general.launchAtLoginOtherDesc')
              "
            />
            <div class="ui-inset space-y-2 p-3.5">
              <ToggleSwitch
                v-model="runtime.launchInLightweightMode"
                :disabled="!runtime.launchAtLogin"
                :label="t('settings.general.launchLightweight')"
                :description="
                  canCompact
                    ? t('settings.general.launchLightweightMacDesc')
                    : t('settings.general.launchLightweightOtherDesc')
                "
              />
              <p
                v-if="runtime.launchAtLogin && runtime.launchInLightweightMode && !runtime.restoreRuntimeStateOnLaunch"
                class="text-xs leading-5 text-amber-700 dark:text-amber-300"
              >
                {{ t("settings.general.launchLightweightTip") }}
              </p>
            </div>
            <ToggleSwitch
              v-model="runtime.restoreRuntimeStateOnLaunch"
              :label="t('settings.general.restoreOnLaunch')"
              :description="t('settings.general.restoreOnLaunchDesc')"
            />
          </div>
          <SaveBar :dirty="runtimeDirty" :busy="runtimeSaving" :error="runtimeError" @save="saveRuntime" />
        </GlassCard>
      </template>

      <!-- Service name, auth & access scope -->
      <GlassCard v-else-if="section === 'connection'" id="settings-auth-scope">
        <div class="ui-section-heading">
          <div>
            <h2>{{ t("settings.connection.title") }}</h2>
            <p>{{ t("settings.connection.desc") }}</p>
          </div>
        </div>
        <div class="ui-stack">
          <TextField
            v-model="runtime.mcpServerName"
            :label="t('settings.connection.serverName')"
            :placeholder="t('settings.connection.serverNamePlaceholder')"
            :hint="t('settings.connection.serverNameHint')"
          />
          <SelectField v-model="runtime.authType" :label="t('settings.connection.authMode')" :options="AUTH_OPTIONS" />
          <ToggleSwitch
            v-model="runtime.allowLocalNoauth"
            :label="t('settings.connection.allowLocalNoauth')"
            :description="t('settings.connection.allowLocalNoauthDesc')"
          />
          <ToggleSwitch
            v-model="runtime.allowLanAccess"
            :label="t('settings.connection.allowLanAccess')"
            :description="t('settings.connection.allowLanAccessDesc')"
          />
          <p v-if="runtime.migrationNotice" class="ui-banner ui-banner--warning">{{ runtime.migrationNotice }}</p>
          <SaveBar :dirty="runtimeDirty" :busy="runtimeSaving" :error="runtimeError" @save="saveRuntime" />
        </div>
      </GlassCard>

      <!-- AI execution: default permissions & allowlist / AI instructions & skill sources -->
      <template v-else-if="section === 'execution'">
        <GeneralContextCard
          v-if="panel === 'context'"
          :runtime="runtime"
          :scan="scan"
          :scanning="scanning"
          :dirty="runtimeDirty"
          :saving="runtimeSaving"
          :error="runtimeError"
          @update-runtime="patchRuntime"
          @scan="scanSources()"
          @save="saveRuntime"
        />

        <GeneralPermissionsCard
          v-else
          :runtime="runtime"
          :dirty="runtimeDirty"
          :saving="runtimeSaving"
          :error="runtimeError"
          @update-runtime="patchRuntime"
          @save="saveRuntime"
        />
      </template>

      <!-- Network proxy -->
      <GeneralProxyCard
        v-else-if="section === 'tools'"
        :proxy="proxy"
        :dirty="proxyDirty"
        :saving="proxySaving"
        :error="proxyError"
        @update-proxy="patchProxy"
        @save="saveProxy"
      />

      <!-- About & System Maintenance -->
      <div v-else-if="section === 'about'" class="ui-bento-grid ui-bento-grid--compact items-stretch">
        <GlassCard>
          <div class="ui-section-heading">
            <div>
              <h2>Coding Tools MCP</h2>
              <p>{{ t("settings.about.tagline", { version: APP_VERSION }) }}</p>
            </div>
            <img :src="appIcon" alt="" class="size-11 rounded-xl" />
          </div>
          <p class="ui-secondary text-sm leading-6">{{ t("settings.about.summary") }}</p>
          <div class="ui-actions mt-5">
            <BaseButton variant="secondary" :busy="checkingUpdate" @click="checkUpdate">{{ t("settings.about.checkUpdate") }}</BaseButton>
            <BaseButton variant="ghost" @click="openRepository">{{ t("settings.about.repoAndHelp") }}</BaseButton>
          </div>
        </GlassCard>

        <GlassCard>
          <div class="ui-section-heading">
            <div>
              <h2>{{ t("settings.about.memoryTitle") }}</h2>
              <p>{{ t("settings.about.memoryDesc") }}</p>
            </div>
          </div>
          <div class="ui-inset p-3.5 text-xs text-[var(--ui-text-secondary)]">
            {{ memoryHint || t("settings.about.memoryUnavailable") }}
          </div>
          <div class="ui-actions mt-4">
            <BaseButton variant="secondary" size="sm" @click="refreshMemory">{{ t("settings.about.refreshMemory") }}</BaseButton>
            <BaseButton variant="ghost" size="sm" :busy="releasingUi" @click="releaseUi">{{ t("settings.about.releaseUi") }}</BaseButton>
            <BaseButton v-if="canCompact" variant="secondary" size="sm" @click="compactUi">{{ t("settings.about.compactUi") }}</BaseButton>
          </div>
        </GlassCard>
      </div>
    </fieldset>
  </div>
</template>
