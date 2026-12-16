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
const prompt = computed(() => `Please use ${effectiveServerName.value} to call workspace_list and list available workspaces; then ask me which workspace to enter first without guessing paths.`);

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
    showToast("Gemini MCP URL copied", { kind: "success" });
  } catch (error) {
    showToast(String(error), { title: "Copy failed", kind: "error" });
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
    showToast("Generated local bridge credentials and copied command", { kind: "success" });
  } catch (error) {
    showToast(String(error), { title: "Failed to prepare or copy", kind: "error" });
  } finally {
    preparingBridge.value = false;
  }
}

async function copyPrompt() {
  try {
    await navigator.clipboard.writeText(prompt.value);
    showToast("Verification prompt copied", { kind: "success" });
  } catch (error) {
    showToast(String(error), { title: "Copy failed", kind: "error" });
  }
}

async function openGemini(url: string) {
  try {
    await openUrl(url);
  } catch (error) {
    showToast(String(error), { title: "Failed to open Gemini", kind: "error" });
  }
}
</script>

<template>
  <GlassCard id="settings-gemini-connector">
    <div class="ui-section-heading">
      <div>
        <h2>Gemini App · MCP Connection</h2>
        <p>Connect to the running Global MCP. Local MCP uses a local command without a public tunnel; Cloud MCP continues using an HTTPS URL.</p>
      </div>
      <span class="text-xs font-medium" :class="(mode === 'local' ? localPreflight.ready : preflight.ready) ? 'text-[var(--ui-success)]' : 'text-[var(--ui-text-muted)]'">
        {{ (mode === 'local' ? localPreflight.ready : preflight.ready) ? 'Preflight checks passed' : 'Connection prerequisites not met' }}
      </span>
    </div>

    <div class="mt-4 flex flex-wrap gap-2" role="group" aria-label="Gemini MCP connection mode">
      <BaseButton size="sm" :variant="mode === 'local' ? 'primary' : 'secondary'" :aria-pressed="mode === 'local'" @click="mode = 'local'">Local MCP · Local</BaseButton>
      <BaseButton size="sm" :variant="mode === 'cloud' ? 'primary' : 'secondary'" :aria-pressed="mode === 'cloud'" @click="mode = 'cloud'">Cloud MCP · Public</BaseButton>
    </div>

    <template v-if="mode === 'local'">
      <div class="ui-inset mt-4 space-y-3 p-3">
        <div>
          <span class="text-xs text-[var(--ui-text-muted)]">Server Name</span>
          <strong class="mt-1 block text-sm">{{ effectiveServerName }}</strong>
        </div>
        <div>
          <span class="text-xs text-[var(--ui-text-muted)]">Description</span>
          <p class="mt-1 text-xs">Coding Tools MCP local workspace management and dev tools. Reuses the running Global MCP.</p>
        </div>
        <div class="flex min-w-0 flex-wrap items-center gap-3">
          <div class="min-w-0 flex-1">
            <span class="text-xs text-[var(--ui-text-muted)]">Command (paste into Gemini Local MCP → Command)</span>
            <code class="mt-1 block break-all text-xs">{{ localPreflight.command || 'Current local endpoint is invalid; unable to generate command' }}</code>
          </div>
          <BaseButton variant="secondary" size="sm" :disabled="!localPreflight.canCopy || preparingBridge" @click="copyLocalCommand">
            <Check v-if="localCopied && !localPreflight.needsPrepare" :size="13" />
            <Copy v-else :size="13" />
            {{ preparingBridge ? 'Preparing…' : localPreflight.needsPrepare ? 'Generate Credentials & Copy' : localCopied ? 'Copied' : 'Copy Command' }}
          </BaseButton>
        </div>
        <div class="grid gap-1 text-xs text-[var(--ui-text-muted)]">
          <span>{{ 'Bridge binary: ' }}<code>{{ bridgeStatus?.binaryPath || GEMINI_LOCAL_DEFAULT_BIN }}</code>{{ ' (' }}{{ bridgeStatus?.binaryReady ? 'Ready' : 'Click the button on the right to auto-generate' }})</span>
          <span v-if="props.authType === 'oauth'">{{ 'Credentials file (0600 permissions for current user only): ' }}<code>{{ bridgeStatus?.authFilePath || GEMINI_LOCAL_AUTH_FILE }}</code></span>
        </div>
      </div>
      <div v-if="localPreflight.issues.length" class="ui-banner ui-banner--warning mt-3" role="status">
        <ul class="list-disc space-y-1 pl-5 text-xs leading-5">
          <li v-for="issue in localPreflight.issues" :key="issue">{{ issue }}</li>
        </ul>
      </div>
      <p v-else class="mt-3 text-xs text-[var(--ui-text-muted)]">Local native stdio bridge and credentials are ready (sub-millisecond startup, no Node.js / npx needed); this does not mean Gemini has saved or connected yet.</p>
      <div class="mt-4 space-y-2 text-xs leading-6 text-[var(--ui-text-secondary)]">
        <h3 class="text-sm font-semibold text-[var(--ui-text)]">Local Connection Steps</h3>
        <ol class="list-decimal space-y-1 pl-5">
          <li>{{ `Confirm Global MCP is running locally, then click "${localPreflight.needsPrepare ? 'Generate Credentials & Copy' : 'Copy Command'}" above to auto-generate the bridge binary and protected OAuth credentials and copy the command.` }}</li>
          <li>{{ `In Gemini's "Configure custom connected apps", choose Local MCP and enter "${effectiveServerName}" as the server name.` }}</li>
          <li>Paste the full native command above into the "Command" field; you can fill "Description" with Coding Tools MCP local tools.</li>
          <li>{{ 'If Gemini blocks local bridge network access by default, allow network access to ' }}<code>127.0.0.1</code>{{ ' in Gemini\'s Sandbox Settings; the default sandbox already reads the bridge binary and credentials under ' }}<code>~/.local</code>, so you do not need to disable the entire sandbox.</li>
          <li>After saving, verify the connection via workspace_list. If MCP.MCPError code=4 appears, click "Show Logs" to check whether Global MCP is running or whether the sandbox is blocking loopback networking.</li>
        </ol>
        <p>{{ 'The built-in native Rust ' }}<code>mcp-stdio</code>{{ ' bridge forwards Gemini\'s stdio MCP directly to local HTTP /mcp with <10ms cold start, avoiding Gemini\'s ~5s import timeout and requiring no Node.js / npx or interactive browser auth.' }}</p>
        <p>The local command only works for Gemini clients that can execute local processes. If your Gemini web environment cannot run local processes, use Cloud MCP instead.</p>
      </div>
    </template>

    <div v-if="mode === 'cloud'" class="ui-inset mt-4 space-y-3 p-3">
      <div>
        <span class="text-xs text-[var(--ui-text-muted)]">{{ 'Public MCP Display Name (customizable in "Auth & Access Scope")' }}</span>
        <strong class="mt-1 block text-sm">{{ effectiveServerName }}</strong>
      </div>
      <div class="flex min-w-0 flex-wrap items-center gap-3">
        <div class="min-w-0 flex-1">
          <span class="text-xs text-[var(--ui-text-muted)]">Gemini Custom MCP Server URL</span>
          <code class="mt-1 block break-all text-xs">{{ preflight.validEndpoint ? endpoint : 'No valid public HTTPS /mcp URL available yet' }}</code>
        </div>
        <BaseButton variant="secondary" size="sm" :disabled="!preflight.canCopy" @click="copyEndpoint">
          <Check v-if="copied" :size="13" />
          <Copy v-else :size="13" />
          {{ copied ? 'Copied' : 'Copy URL' }}
        </BaseButton>
      </div>
    </div>

    <div v-if="mode === 'cloud' && preflight.issues.length" class="ui-banner ui-banner--warning mt-3" role="status">
      <div>
        <strong class="text-xs">Preflight Checks</strong>
        <ul class="mt-2 list-disc space-y-1 pl-5 text-xs leading-5">
          <li v-for="issue in preflight.issues" :key="issue">{{ issue }}</li>
        </ul>
      </div>
    </div>
    <p v-else-if="mode === 'cloud'" class="mt-3 text-xs text-[var(--ui-text-muted)]">
      Local service, OAuth, and public reachability checks passed. This does not mean your Gemini account is authorized yet.
    </p>

    <div v-if="mode === 'cloud'" class="mt-4 space-y-2 text-xs leading-6 text-[var(--ui-text-secondary)]">
      <h3 class="text-sm font-semibold text-[var(--ui-text)]">Connection Steps</h3>
      <ol class="list-decimal space-y-1 pl-5">
        <li>Ensure the MCP service is running, public health check passed, and auth mode is OAuth.</li>
        <li>In Gemini Web, open Settings → Connected Apps → Custom apps → Add custom app.</li>
        <li>Paste the HTTPS /mcp URL above and complete OAuth authorization in Gemini (Dynamic Client Registration / DCR preferred).</li>
        <li>Enable the app in a Gemini chat and verify with workspace_list; mobile access uses the same Google account.</li>
      </ol>
      <p>Eligibility: US region, age 18+, personal Google account, English UI, and Keep Activity enabled. Availability depends on Gemini account and regional eligibility.</p>
      <p>Authorize only needed workspaces and keep MCP execution policies and sensitive-action confirmations enabled. Never add a Bearer Token, Client Secret, or auth token to the URL.</p>
    </div>

    <div class="mt-4 flex flex-wrap gap-2">
      <BaseButton size="sm" variant="secondary" @click="openGemini(GEMINI_APP_URL)">
        <ExternalLink :size="13" /> Open Gemini
      </BaseButton>
      <BaseButton size="sm" variant="ghost" @click="openGemini(GEMINI_DEVELOPER_MODE_URL)">
        <ExternalLink :size="13" /> Developer Mode
      </BaseButton>
      <BaseButton size="sm" variant="ghost" @click="copyPrompt">
        <Copy :size="13" /> Copy Verification Prompt
      </BaseButton>
    </div>
  </GlassCard>
</template>
