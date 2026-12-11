<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { Check, Copy, ExternalLink } from "@lucide/vue";
import BaseButton from "../ui/BaseButton.vue";
import GlassCard from "../ui/GlassCard.vue";
import { openUrl } from "$lib/api/app-info";
import {
  getGeminiLocalBridgeStatus,
  prepareGeminiLocalBridge,
  type GeminiLocalBridgeStatusDto,
} from "$lib/api/global-gateway";
import {
  assessGeminiConnection,
  assessGeminiLocalConnection,
  GEMINI_APP_URL,
  GEMINI_DEVELOPER_MODE_URL,
  GEMINI_LOCAL_AUTH_FILE,
  GEMINI_LOCAL_DEFAULT_BIN,
  GEMINI_LOCAL_SERVER_NAME,
  type GeminiConnectionInput,
} from "$lib/gemini-connector";
import { showToast } from "$lib/stores/toast";
import { t } from "$lib/i18n";

const props = defineProps<GeminiConnectionInput & { localEndpoint: string; serverName?: string }>();
const effectiveServerName = computed(() => props.serverName?.trim() || GEMINI_LOCAL_SERVER_NAME);
const mode = ref<"local" | "cloud">("local");
const bridgeStatus = ref<GeminiLocalBridgeStatusDto | null>(null);
const preparingBridge = ref(false);
const preflight = computed(() => assessGeminiConnection({
  endpoint: props.endpoint,
  publicEnabled: props.publicEnabled,
  mcpRunning: props.mcpRunning,
  authType: props.authType,
  publicHealth: props.publicHealth,
  configDirty: props.configDirty,
}));
const localPreflight = computed(() => assessGeminiLocalConnection({
  localEndpoint: props.localEndpoint,
  mcpRunning: props.mcpRunning,
  authType: props.authType,
  bridgeCommand: bridgeStatus.value?.command,
  binaryReady: bridgeStatus.value?.binaryReady,
  credentialsReady: bridgeStatus.value?.credentialsReady,
  bridgeIssue: bridgeStatus.value?.issue,
}));
const copied = ref(false);
const localCopied = ref(false);
const prompt = computed(() => t("gemini.promptText", { serverName: effectiveServerName.value }));

const BRIDGE_REFRESH_DEBOUNCE_MS = 60;
const COPY_FEEDBACK_MS = 1800;
let bridgeRefreshTimer: ReturnType<typeof setTimeout> | undefined;
let copiedResetTimer: ReturnType<typeof setTimeout> | undefined;
let localCopiedResetTimer: ReturnType<typeof setTimeout> | undefined;
let bridgeRefreshSeq = 0;

async function refreshBridgeStatus() {
  const seq = ++bridgeRefreshSeq;
  try {
    const next = await getGeminiLocalBridgeStatus();
    if (seq === bridgeRefreshSeq) bridgeStatus.value = next;
  } catch (error) {
    if (seq === bridgeRefreshSeq) {
      bridgeStatus.value = null;
      console.warn("[GeminiAppConnector] failed to load local bridge status:", error);
    }
  }
}

watch(
  () => [props.localEndpoint, props.authType],
  () => {
    if (bridgeRefreshTimer !== undefined) clearTimeout(bridgeRefreshTimer);
    bridgeRefreshTimer = setTimeout(() => {
      bridgeRefreshTimer = undefined;
      void refreshBridgeStatus();
    }, BRIDGE_REFRESH_DEBOUNCE_MS);
  },
  { immediate: true },
);

onBeforeUnmount(() => {
  bridgeRefreshSeq += 1;
  if (bridgeRefreshTimer !== undefined) clearTimeout(bridgeRefreshTimer);
  if (copiedResetTimer !== undefined) clearTimeout(copiedResetTimer);
  if (localCopiedResetTimer !== undefined) clearTimeout(localCopiedResetTimer);
});

async function copyEndpoint() {
  if (!preflight.value.canCopy) return;
  try {
    await navigator.clipboard.writeText(props.endpoint);
    copied.value = true;
    if (copiedResetTimer !== undefined) clearTimeout(copiedResetTimer);
    copiedResetTimer = setTimeout(() => {
      copied.value = false;
      copiedResetTimer = undefined;
    }, COPY_FEEDBACK_MS);
    showToast(t("gemini.toast.endpointCopied"), { kind: "success" });
  } catch (error) {
    showToast(String(error), { title: t("gemini.toast.copyFailed"), kind: "error" });
  }
}

async function copyLocalCommand() {
  if (!localPreflight.value.canCopy || preparingBridge.value) return;
  preparingBridge.value = true;
  try {
    const status = await prepareGeminiLocalBridge();
    bridgeStatus.value = status;
    await navigator.clipboard.writeText(status.command);
    localCopied.value = true;
    if (localCopiedResetTimer !== undefined) clearTimeout(localCopiedResetTimer);
    localCopiedResetTimer = setTimeout(() => {
      localCopied.value = false;
      localCopiedResetTimer = undefined;
    }, COPY_FEEDBACK_MS);
    showToast(t("gemini.toast.localCommandCopied"), { kind: "success" });
  } catch (error) {
    showToast(String(error), { title: t("gemini.toast.prepareOrCopyFailed"), kind: "error" });
  } finally {
    preparingBridge.value = false;
  }
}

async function copyPrompt() {
  try {
    await navigator.clipboard.writeText(prompt.value);
    showToast(t("gemini.toast.promptCopied"), { kind: "success" });
  } catch (error) {
    showToast(String(error), { title: t("gemini.toast.copyFailed"), kind: "error" });
  }
}

async function openGemini(url: string) {
  try {
    await openUrl(url);
  } catch (error) {
    showToast(String(error), { title: t("gemini.toast.openFailed"), kind: "error" });
  }
}
</script>

<template>
  <GlassCard id="settings-gemini-connector">
    <div class="ui-section-heading">
      <div>
        <h2>{{ t("gemini.header.title") }}</h2>
        <p>{{ t("gemini.header.desc") }}</p>
      </div>
      <span class="text-xs font-medium" :class="(mode === 'local' ? localPreflight.ready : preflight.ready) ? 'text-[var(--ui-success)]' : 'text-[var(--ui-text-muted)]'">
        {{ (mode === 'local' ? localPreflight.ready : preflight.ready) ? t("gemini.header.preflightReady") : t("gemini.header.preflightNotReady") }}
      </span>
    </div>

    <div class="mt-4 flex flex-wrap gap-2" role="group" :aria-label="t('gemini.mode.ariaLabel')">
      <BaseButton size="sm" :variant="mode === 'local' ? 'primary' : 'secondary'" :aria-pressed="mode === 'local'" @click="mode = 'local'">{{ t("gemini.mode.local") }}</BaseButton>
      <BaseButton size="sm" :variant="mode === 'cloud' ? 'primary' : 'secondary'" :aria-pressed="mode === 'cloud'" @click="mode = 'cloud'">{{ t("gemini.mode.cloud") }}</BaseButton>
    </div>

    <template v-if="mode === 'local'">
      <div class="ui-inset mt-4 space-y-3 p-3">
        <div>
          <span class="text-xs text-[var(--ui-text-muted)]">{{ t("gemini.local.serverNameLabel") }}</span>
          <strong class="mt-1 block text-sm">{{ effectiveServerName }}</strong>
        </div>
        <div>
          <span class="text-xs text-[var(--ui-text-muted)]">{{ t("gemini.local.descLabel") }}</span>
          <p class="mt-1 text-xs">{{ t("gemini.local.descText") }}</p>
        </div>
        <div class="flex min-w-0 flex-wrap items-center gap-3">
          <div class="min-w-0 flex-1">
            <span class="text-xs text-[var(--ui-text-muted)]">{{ t("gemini.local.commandLabel") }}</span>
            <code class="mt-1 block break-all text-xs">{{ localPreflight.command || t("gemini.local.commandInvalid") }}</code>
          </div>
          <BaseButton variant="secondary" size="sm" :disabled="!localPreflight.canCopy || preparingBridge" @click="copyLocalCommand">
            <Check v-if="localCopied && !localPreflight.needsPrepare" :size="13" />
            <Copy v-else :size="13" />
            {{ preparingBridge ? t("gemini.local.preparing") : localPreflight.needsPrepare ? t("gemini.local.generateAndCopy") : localCopied ? t("common.copied") : t("gemini.local.copyCommand") }}
          </BaseButton>
        </div>
        <div class="grid gap-1 text-xs text-[var(--ui-text-muted)]">
          <span>{{ t("gemini.local.bridgeEntryLabel") }}<code>{{ bridgeStatus?.binaryPath || GEMINI_LOCAL_DEFAULT_BIN }}</code>{{ t("gemini.local.parenOpen") }}{{ bridgeStatus?.binaryReady ? t("gemini.local.bridgeReady") : t("gemini.local.bridgeAutoGenerate") }}{{ t("gemini.local.parenClose") }}</span>
          <span v-if="props.authType === 'oauth'">{{ t("gemini.local.credentialsFileLabel") }}<code>{{ bridgeStatus?.authFilePath || GEMINI_LOCAL_AUTH_FILE }}</code></span>
        </div>
      </div>
      <div v-if="localPreflight.issues.length" class="ui-banner ui-banner--warning mt-3" role="status">
        <ul class="list-disc space-y-1 pl-5 text-xs leading-5">
          <li v-for="issue in localPreflight.issues" :key="issue">{{ issue }}</li>
        </ul>
      </div>
      <p v-else class="mt-3 text-xs text-[var(--ui-text-muted)]">{{ t("gemini.local.readyHint") }}</p>
      <div class="mt-4 space-y-2 text-xs leading-6 text-[var(--ui-text-secondary)]">
        <h3 class="text-sm font-semibold text-[var(--ui-text)]">{{ t("gemini.local.stepsTitle") }}</h3>
        <ol class="list-decimal space-y-1 pl-5">
          <li>{{ t("gemini.local.step1", { action: localPreflight.needsPrepare ? t("gemini.local.generateAndCopy") : t("gemini.local.copyCommand") }) }}</li>
          <li>{{ t("gemini.local.step2", { serverName: effectiveServerName }) }}</li>
          <li>{{ t("gemini.local.step3") }}</li>
          <li>{{ t("gemini.local.step4Before") }}<code>127.0.0.1</code>{{ t("gemini.local.step4Mid") }}<code>~/.local</code>{{ t("gemini.local.step4After") }}</li>
          <li>{{ t("gemini.local.step5") }}</li>
        </ol>
        <p>{{ t("gemini.local.bridgeNoteBefore") }}<code>mcp-stdio</code>{{ t("gemini.local.bridgeNoteAfter") }}</p>
        <p>{{ t("gemini.local.scopeNote") }}</p>
      </div>
    </template>

    <div v-if="mode === 'cloud'" class="ui-inset mt-4 space-y-3 p-3">
      <div>
        <span class="text-xs text-[var(--ui-text-muted)]">{{ t("gemini.cloud.serverNameLabel") }}</span>
        <strong class="mt-1 block text-sm">{{ effectiveServerName }}</strong>
      </div>
      <div class="flex min-w-0 flex-wrap items-center gap-3">
        <div class="min-w-0 flex-1">
          <span class="text-xs text-[var(--ui-text-muted)]">{{ t("gemini.cloud.endpointLabel") }}</span>
          <code class="mt-1 block break-all text-xs">{{ preflight.validEndpoint ? endpoint : t("gemini.cloud.endpointUnavailable") }}</code>
        </div>
        <BaseButton variant="secondary" size="sm" :disabled="!preflight.canCopy" @click="copyEndpoint">
          <Check v-if="copied" :size="13" />
          <Copy v-else :size="13" />
          {{ copied ? t("common.copied") : t("gemini.cloud.copyUrl") }}
        </BaseButton>
      </div>
    </div>

    <div v-if="mode === 'cloud' && preflight.issues.length" class="ui-banner ui-banner--warning mt-3" role="status">
      <div>
        <strong class="text-xs">{{ t("gemini.cloud.preflightTitle") }}</strong>
        <ul class="mt-2 list-disc space-y-1 pl-5 text-xs leading-5">
          <li v-for="issue in preflight.issues" :key="issue">{{ issue }}</li>
        </ul>
      </div>
    </div>
    <p v-else-if="mode === 'cloud'" class="mt-3 text-xs text-[var(--ui-text-muted)]">
      {{ t("gemini.cloud.preflightPassedHint") }}
    </p>

    <div v-if="mode === 'cloud'" class="mt-4 space-y-2 text-xs leading-6 text-[var(--ui-text-secondary)]">
      <h3 class="text-sm font-semibold text-[var(--ui-text)]">{{ t("gemini.cloud.stepsTitle") }}</h3>
      <ol class="list-decimal space-y-1 pl-5">
        <li>{{ t("gemini.cloud.step1") }}</li>
        <li>{{ t("gemini.cloud.step2") }}</li>
        <li>{{ t("gemini.cloud.step3") }}</li>
        <li>{{ t("gemini.cloud.step4") }}</li>
      </ol>
      <p>{{ t("gemini.cloud.eligibilityNote") }}</p>
      <p>{{ t("gemini.cloud.securityNote") }}</p>
    </div>

    <div class="mt-4 flex flex-wrap gap-2">
      <BaseButton size="sm" variant="secondary" @click="openGemini(GEMINI_APP_URL)">
        <ExternalLink :size="13" /> {{ t("gemini.actions.openGemini") }}
      </BaseButton>
      <BaseButton size="sm" variant="ghost" @click="openGemini(GEMINI_DEVELOPER_MODE_URL)">
        <ExternalLink :size="13" /> Developer Mode
      </BaseButton>
      <BaseButton size="sm" variant="ghost" @click="copyPrompt">
        <Copy :size="13" /> {{ t("gemini.actions.copyPrompt") }}
      </BaseButton>
    </div>
  </GlassCard>
</template>
