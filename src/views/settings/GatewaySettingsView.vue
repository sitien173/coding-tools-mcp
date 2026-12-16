<script setup lang="ts">
import { Activity, Check, Copy, Globe2, Play, RefreshCw, Square } from "@lucide/vue";
import { computed, ref, watch } from "vue";
import { useRouter } from "vue-router";
import GatewayHealthCard from "$src/components/settings/GatewayHealthCard.vue";
import GatewayTunnelConfigCard from "$src/components/settings/GatewayTunnelConfigCard.vue";
import GeminiAppConnector from "$src/components/settings/GeminiAppConnector.vue";
import LocalClientSetup from "$src/components/settings/LocalClientSetup.vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import StatusPill from "$src/components/ui/StatusPill.vue";
import { getGlobalRuntimeSettings } from "$lib/api/settings";
import { useGatewaySettings } from "$lib/settings/use-gateway-settings";
import { recordConnectionHealth } from "$lib/stores/health";

const props = withDefaults(
  defineProps<{
    panel?: "gateway" | "gemini";
    showHealth?: boolean;
  }>(),
  { panel: "gateway" },
);

const router = useRouter();
const connectionMode = ref<"local" | "remote">("local");
const advancedOpen = ref(false);
const healthOpen = ref(false);
watch(() => props.showHealth, value => { if (value) healthOpen.value = true; }, { immediate: true });

const {
  config,
  error,
  loadError,
  healthError,
  tunnelActionError,
  health,
  authType,
  mcpServerName,
  loading,
  saving,
  busy,
  checking,
  healthCheckFailed,
  copiedEndpoint,
  running,
  canForceRestartCloudflare,
  dirty,
  mcpState,
  mcpDetail,
  tunnelState,
  tunnelLabel,
  tunnelDetail,
  localEndpoint,
  publicEndpoint,
  publicEndpointAvailable,
  publicEndpointStale,
  geminiPublicHealth,
  healthSummary,
  healthSummaryStatus,
  lastCheckedLabel,
  tunnelOptions,
  frpOptions,
  patchConfig,
  refresh,
  saveConfig,
  start,
  stop,
  restartCloudflareTunnel,
  runHealth: checkServiceHealth,
  copyEndpoint,
} = useGatewaySettings({
  panel: () => props.panel,
  loadRuntimeSettings: getGlobalRuntimeSettings,
  onRecordHealth: recordConnectionHealth,
});
const showPublic = computed(() => connectionMode.value === "remote" || config.enabled);
function runHealth() {
  healthOpen.value = true;
  return checkServiceHealth();
}
</script>

<template>
  <div id="settings-gateway" class="ui-stack">
    <div v-if="loadError" class="ui-banner ui-banner--warning" role="alert" aria-live="assertive">
      <span>{{ loadError }}</span>
      <BaseButton variant="secondary" @click="refresh()">Retry</BaseButton>
    </div>

    <template v-if="panel === 'gemini'">
      <GeminiAppConnector
        :endpoint="publicEndpoint"
        :local-endpoint="localEndpoint"
        :server-name="mcpServerName"
        :public-enabled="config.enabled"
        :mcp-running="running"
        :auth-type="authType"
        :public-health="geminiPublicHealth"
        :config-dirty="dirty"
      />
    </template>

    <template v-else>
      <GlassCard>
        <div class="section-heading flex flex-wrap items-start justify-between gap-4">
          <div class="flex min-w-0 items-center gap-3">
            <div class="grid h-11 w-11 shrink-0 place-items-center rounded-[var(--ui-radius-row)] bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
              <Globe2 :size="20" />
            </div>
            <div class="min-w-0">
              <h2 class="text-base font-semibold">Step 1 · Start MCP Service</h2>
              <p class="mt-1 text-xs text-[var(--ui-text-muted)]">Let AI access your authorized projects. Local connection is recommended by default—no public tunnel required.</p>
            </div>
          </div>
          <div class="status-summary-grid" aria-label="Connection status">
            <div class="status-summary">
              <span class="text-xs text-[var(--ui-text-muted)]">Local MCP</span>
              <StatusPill :status="mcpState" />
              <span class="text-xs text-[var(--ui-text-muted)]">{{ mcpDetail }}</span>
            </div>
            <div v-if="showPublic" class="status-summary">
              <span class="text-xs text-[var(--ui-text-muted)]">Public Tunnel</span>
              <StatusPill :status="tunnelState" :label="tunnelLabel" />
              <span class="text-xs text-[var(--ui-text-muted)]">{{ tunnelDetail }}</span>
            </div>
          </div>
        </div>

        <div class="mt-4 flex flex-wrap gap-2">
          <BaseButton :busy="busy && !running" :disabled="running || loading" @click="start">
            <Play v-if="!(busy && !running)" :size="13" />{{ running ? 'MCP Service Running' : 'Start MCP Service' }}
          </BaseButton>
          <BaseButton v-if="running" variant="secondary" :busy="busy" :disabled="busy" @click="stop">
            <Square v-if="!busy" :size="12" />Stop Service
          </BaseButton>
          <BaseButton variant="ghost" :busy="loading" :disabled="busy" @click="refresh()">
            <RefreshCw v-if="!loading" :size="13" />Refresh Status
          </BaseButton>
        </div>
      </GlassCard>


      <GlassCard>
        <div class="ui-section-heading">
          <div><h2>Step 2 · Choose AI Client Connection</h2><p>Prefer local connection on the same computer; choose public connection for web or remote clients.</p></div>
        </div>
        <div class="mt-3 grid gap-2 sm:grid-cols-2" role="group" aria-label="Connection mode">
          <button type="button" class="ui-inset p-3 text-left" :class="connectionMode === 'local' ? 'border-[var(--ui-accent)]' : ''" :aria-pressed="connectionMode === 'local'" @click="connectionMode = 'local'">
            <strong class="text-sm">Local Connection (Recommended)</strong>
            <p class="mt-1 text-xs text-[var(--ui-text-muted)]">Codex, Claude Code, Cursor, and other local clients</p>
          </button>
          <button type="button" class="ui-inset p-3 text-left" :class="connectionMode === 'remote' ? 'border-[var(--ui-accent)]' : ''" :aria-pressed="connectionMode === 'remote'" @click="connectionMode = 'remote'">
            <strong class="text-sm">{{ 'Web & Remote Connection' }}</strong>
            <p class="mt-1 text-xs text-[var(--ui-text-muted)]">ChatGPT, Gemini web, and other remote-MCP clients</p>
          </button>
        </div>
        <div v-if="!running" class="mt-3 text-xs text-[var(--ui-text-muted)]">Start the MCP service first before configuring clients.</div>
        <div class="mt-3 grid gap-2">
          <div v-if="connectionMode === 'local'" class="endpoint-row ui-inset p-3">
            <div class="min-w-0 flex-1">
              <span class="text-xs text-[var(--ui-text-muted)]">Local MCP Endpoint</span>
              <code class="mt-1 block break-all text-xs">{{ localEndpoint }}</code>
            </div>
            <BaseButton
              variant="ghost"
              size="sm"
              :disabled="!running || loading"
              :aria-label="copiedEndpoint === 'local' ? 'Local endpoint copied' : 'Copy local endpoint'"
              @click="copyEndpoint('local')"
            >
              <Check v-if="copiedEndpoint === 'local'" :size="13" class="text-[var(--ui-success)]" />
              <Copy v-else :size="13" />
              {{ copiedEndpoint === "local" ? 'Copied' : 'Copy' }}
            </BaseButton>
          </div>
          <div v-else class="endpoint-row ui-inset p-3" :class="publicEndpointStale ? 'endpoint-row--stale' : undefined">
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2">
                <span class="text-xs text-[var(--ui-text-muted)]">Public MCP Endpoint</span>
                <span v-if="publicEndpointStale" class="text-[11px] text-[var(--ui-warning)]">Recent address</span>
              </div>
              <code class="mt-1 block break-all text-xs">{{ publicEndpoint }}</code>
            </div>
            <BaseButton
              v-if="publicEndpointAvailable"
              :disabled="!running || publicEndpointStale || loading"
              variant="ghost"
              size="sm"
              :aria-label="copiedEndpoint === 'public' ? 'Public endpoint copied' : 'Copy public endpoint'"
              @click="copyEndpoint('public')"
            >
              <Check v-if="copiedEndpoint === 'public'" :size="13" class="text-[var(--ui-success)]" />
              <Copy v-else :size="13" />
              {{ copiedEndpoint === "public" ? 'Copied' : 'Copy' }}
            </BaseButton>
          </div>
        </div>

        <p v-if="connectionMode === 'local'" class="mt-3 text-xs leading-6 text-[var(--ui-text-secondary)]">Add an MCP server in an AI client that supports Streamable HTTP using the address above, and authorize according to the current auth mode. Clients that only support stdio can use the native bridge; do not disable security settings for convenience.</p>
        <p v-else class="mt-3 text-xs leading-6 text-[var(--ui-text-secondary)]">Configure a public HTTPS tunnel and access auth first, then add the MCP URL in your AI client and authorize. Do not append secrets to the URL.</p>
        <div class="mt-3 flex flex-wrap gap-2">
          <BaseButton v-if="connectionMode === 'remote'" variant="secondary" size="sm" @click="advancedOpen = true">Configure Public Connection</BaseButton>
          <BaseButton variant="secondary" size="sm" @click="router.push('/settings/connection?panel=gemini')">Gemini Setup Guide</BaseButton>
          <BaseButton variant="ghost" size="sm" @click="router.push('/settings/connection?panel=auth')">Access Auth</BaseButton>
        </div>
      </GlassCard>

      <LocalClientSetup v-if="connectionMode === 'local'" :running="running" :endpoint="localEndpoint" @open-backups="router.push('/settings/connection?panel=upstream-mcp&backups=1')" />
      <GlassCard v-else>
        <div class="ui-section-heading"><div><h2>ChatGPT Web Setup</h2><p>For accounts that support custom remote MCP apps.</p></div></div>
        <ol class="mt-2 list-decimal space-y-1 pl-5 text-xs leading-6 text-[var(--ui-text-secondary)]">
          <li>Enable public HTTPS connection and verify reachability.</li>
          <li>Create a connection in ChatGPT's custom app or MCP settings and enter the public MCP URL.</li>
          <li>Authorize using the current auth mode, enable the connection in a new chat, and verify workspace_list.</li>
        </ol>
        <p class="mt-2 text-xs text-[var(--ui-text-muted)]">Entry points vary across accounts, versions, and clients; this page will not enable public access or disable auth for you.</p>
      </GlassCard>

      <GlassCard>
        <div class="ui-section-heading">
          <div><h2>Step 3 · Verify Connection</h2><p>Ask the AI to call workspace_list in chat. Seeing your projects confirms the client is connected.</p></div>
        </div>
        <div class="mt-3 flex flex-wrap gap-2">
          <BaseButton variant="secondary" size="sm" :busy="checking" :disabled="busy" @click="runHealth">
            <Activity v-if="!checking" :size="13" />Check Service Status
          </BaseButton>
          <BaseButton variant="ghost" size="sm" :aria-expanded="healthOpen" @click="healthOpen = !healthOpen">{{ healthOpen ? 'Hide Diagnostics' : 'View Diagnostics' }}</BaseButton>
        </div>
      </GlassCard>

      <div class="ui-stack">
        <BaseButton variant="secondary" :aria-expanded="advancedOpen || dirty" :disabled="dirty" @click="advancedOpen = !advancedOpen">{{ advancedOpen || dirty ? 'Hide Advanced Connection Settings' : 'Show Advanced Connection Settings (Port, Cloudflare, FRP)' }}</BaseButton>
        <GatewayTunnelConfigCard
          v-if="advancedOpen || dirty"
          :config="config"
          :tunnel-state="tunnelState"
          :tunnel-label="tunnelLabel"
          :tunnel-options="tunnelOptions"
          :frp-options="frpOptions"
          :can-force-restart-cloudflare="canForceRestartCloudflare"
          :tunnel-action-error="tunnelActionError"
          :dirty="dirty"
          :saving="saving"
          :busy="busy"
          :loading="loading"
          :checking="checking"
          :load-error="loadError"
          :error="error"
          @update-config="patchConfig"
          @save="saveConfig"
          @restart-cloudflare="restartCloudflareTunnel"
        />

        <GatewayHealthCard
          v-if="healthOpen"
          :health="health"
          :health-summary-status="healthSummaryStatus"
          :health-summary="healthSummary"
          :last-checked-label="lastCheckedLabel"
          :health-error="healthError"
          :checking="checking"
          :health-check-failed="healthCheckFailed"
          :busy="busy"
          :can-force-restart-cloudflare="canForceRestartCloudflare"
          @restart-cloudflare="restartCloudflareTunnel"
        />
      </div>
    </template>
  </div>
</template>

<style scoped>
.section-heading { min-width: 0; }
.status-summary-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(150px, 1fr));
  gap: 8px;
  min-width: min(100%, 340px);
}
.status-summary {
  display: grid;
  grid-template-columns: auto auto;
  align-items: center;
  gap: 4px 8px;
  min-width: 0;
  padding: 10px 12px;
  border: 1px solid var(--ui-line);
  border-radius: var(--ui-radius-row);
  background: var(--ui-surface-subtle);
}
.status-summary > span:last-child { grid-column: 1 / -1; overflow-wrap: anywhere; }
.endpoint-row {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}
.endpoint-row--stale { border-color: color-mix(in srgb, var(--ui-warning) 35%, var(--ui-line)); }
@container app-main (max-width: 700px) {
  .status-summary-grid { grid-template-columns: 1fr; min-width: 0; width: 100%; }
}
@container app-main (max-width: 480px) {
  .endpoint-row { align-items: flex-start; flex-wrap: wrap; }
  .endpoint-row > button { margin-left: auto; }
}
</style>
