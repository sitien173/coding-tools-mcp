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
import { t } from "$lib/i18n";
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
      <BaseButton variant="secondary" @click="refresh()">{{ t("common.retry") }}</BaseButton>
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
              <h2 class="text-base font-semibold">{{ t("settings.gateway.step1Title") }}</h2>
              <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.step1Desc") }}</p>
            </div>
          </div>
          <div class="status-summary-grid" :aria-label="t('settings.gateway.statusAria')">
            <div class="status-summary">
              <span class="text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.localMcp") }}</span>
              <StatusPill :status="mcpState" />
              <span class="text-xs text-[var(--ui-text-muted)]">{{ mcpDetail }}</span>
            </div>
            <div v-if="showPublic" class="status-summary">
              <span class="text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.publicTunnel") }}</span>
              <StatusPill :status="tunnelState" :label="tunnelLabel" />
              <span class="text-xs text-[var(--ui-text-muted)]">{{ tunnelDetail }}</span>
            </div>
          </div>
        </div>

        <div class="mt-4 flex flex-wrap gap-2">
          <BaseButton :busy="busy && !running" :disabled="running || loading" @click="start">
            <Play v-if="!(busy && !running)" :size="13" />{{ running ? t("settings.gateway.mcpRunning") : t("settings.gateway.startMcp") }}
          </BaseButton>
          <BaseButton v-if="running" variant="secondary" :busy="busy" :disabled="busy" @click="stop">
            <Square v-if="!busy" :size="12" />{{ t("settings.gateway.stopMcp") }}
          </BaseButton>
          <BaseButton variant="ghost" :busy="loading" :disabled="busy" @click="refresh()">
            <RefreshCw v-if="!loading" :size="13" />{{ t("settings.gateway.refreshStatus") }}
          </BaseButton>
        </div>
      </GlassCard>


      <GlassCard>
        <div class="ui-section-heading">
          <div><h2>{{ t("settings.gateway.step2Title") }}</h2><p>{{ t("settings.gateway.step2Desc") }}</p></div>
        </div>
        <div class="mt-3 grid gap-2 sm:grid-cols-2" role="group" :aria-label="t('settings.gateway.connectionModeAria')">
          <button type="button" class="ui-inset p-3 text-left" :class="connectionMode === 'local' ? 'border-[var(--ui-accent)]' : ''" :aria-pressed="connectionMode === 'local'" @click="connectionMode = 'local'">
            <strong class="text-sm">{{ t("settings.gateway.modeLocalTitle") }}</strong>
            <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.modeLocalDesc") }}</p>
          </button>
          <button type="button" class="ui-inset p-3 text-left" :class="connectionMode === 'remote' ? 'border-[var(--ui-accent)]' : ''" :aria-pressed="connectionMode === 'remote'" @click="connectionMode = 'remote'">
            <strong class="text-sm">{{ t("settings.gateway.modeRemoteTitle") }}</strong>
            <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.modeRemoteDesc") }}</p>
          </button>
        </div>
        <div v-if="!running" class="mt-3 text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.startFirstHint") }}</div>
        <div class="mt-3 grid gap-2">
          <div v-if="connectionMode === 'local'" class="endpoint-row ui-inset p-3">
            <div class="min-w-0 flex-1">
              <span class="text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.localEndpoint") }}</span>
              <code class="mt-1 block break-all text-xs">{{ localEndpoint }}</code>
            </div>
            <BaseButton
              variant="ghost"
              size="sm"
              :disabled="!running || loading"
              :aria-label="copiedEndpoint === 'local' ? t('settings.gateway.localEndpointCopied') : t('settings.gateway.copyLocalEndpoint')"
              @click="copyEndpoint('local')"
            >
              <Check v-if="copiedEndpoint === 'local'" :size="13" class="text-[var(--ui-success)]" />
              <Copy v-else :size="13" />
              {{ copiedEndpoint === "local" ? t("common.copied") : t("common.copy") }}
            </BaseButton>
          </div>
          <div v-else class="endpoint-row ui-inset p-3" :class="publicEndpointStale ? 'endpoint-row--stale' : undefined">
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2">
                <span class="text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.publicEndpoint") }}</span>
                <span v-if="publicEndpointStale" class="text-[11px] text-[var(--ui-warning)]">{{ t("settings.gateway.recentAddress") }}</span>
              </div>
              <code class="mt-1 block break-all text-xs">{{ publicEndpoint }}</code>
            </div>
            <BaseButton
              v-if="publicEndpointAvailable"
              :disabled="!running || publicEndpointStale || loading"
              variant="ghost"
              size="sm"
              :aria-label="copiedEndpoint === 'public' ? t('settings.gateway.publicEndpointCopied') : t('settings.gateway.copyPublicEndpoint')"
              @click="copyEndpoint('public')"
            >
              <Check v-if="copiedEndpoint === 'public'" :size="13" class="text-[var(--ui-success)]" />
              <Copy v-else :size="13" />
              {{ copiedEndpoint === "public" ? t("common.copied") : t("common.copy") }}
            </BaseButton>
          </div>
        </div>

        <p v-if="connectionMode === 'local'" class="mt-3 text-xs leading-6 text-[var(--ui-text-secondary)]">{{ t("settings.gateway.localHint") }}</p>
        <p v-else class="mt-3 text-xs leading-6 text-[var(--ui-text-secondary)]">{{ t("settings.gateway.remoteHint") }}</p>
        <div class="mt-3 flex flex-wrap gap-2">
          <BaseButton v-if="connectionMode === 'remote'" variant="secondary" size="sm" @click="advancedOpen = true">{{ t("settings.gateway.configurePublic") }}</BaseButton>
          <BaseButton variant="secondary" size="sm" @click="router.push('/settings/connection?panel=gemini')">{{ t("settings.gateway.geminiGuide") }}</BaseButton>
          <BaseButton variant="ghost" size="sm" @click="router.push('/settings/connection?panel=auth')">{{ t("settings.gateway.accessAuth") }}</BaseButton>
        </div>
      </GlassCard>

      <LocalClientSetup v-if="connectionMode === 'local'" :running="running" :endpoint="localEndpoint" @open-backups="router.push('/settings/connection?panel=upstream-mcp&backups=1')" />
      <GlassCard v-else>
        <div class="ui-section-heading"><div><h2>{{ t("settings.gateway.chatgptTitle") }}</h2><p>{{ t("settings.gateway.chatgptDesc") }}</p></div></div>
        <ol class="mt-2 list-decimal space-y-1 pl-5 text-xs leading-6 text-[var(--ui-text-secondary)]">
          <li>{{ t("settings.gateway.chatgptStep1") }}</li>
          <li>{{ t("settings.gateway.chatgptStep2") }}</li>
          <li>{{ t("settings.gateway.chatgptStep3") }}</li>
        </ol>
        <p class="mt-2 text-xs text-[var(--ui-text-muted)]">{{ t("settings.gateway.chatgptNote") }}</p>
      </GlassCard>

      <GlassCard>
        <div class="ui-section-heading">
          <div><h2>{{ t("settings.gateway.step3Title") }}</h2><p>{{ t("settings.gateway.step3Desc") }}</p></div>
        </div>
        <div class="mt-3 flex flex-wrap gap-2">
          <BaseButton variant="secondary" size="sm" :busy="checking" :disabled="busy" @click="runHealth">
            <Activity v-if="!checking" :size="13" />{{ t("settings.gateway.checkHealth") }}
          </BaseButton>
          <BaseButton variant="ghost" size="sm" :aria-expanded="healthOpen" @click="healthOpen = !healthOpen">{{ healthOpen ? t("settings.gateway.hideDiagnostics") : t("settings.gateway.showDiagnostics") }}</BaseButton>
        </div>
      </GlassCard>

      <div class="ui-stack">
        <BaseButton variant="secondary" :aria-expanded="advancedOpen || dirty" :disabled="dirty" @click="advancedOpen = !advancedOpen">{{ advancedOpen || dirty ? t("settings.gateway.hideAdvanced") : t("settings.gateway.showAdvanced") }}</BaseButton>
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
