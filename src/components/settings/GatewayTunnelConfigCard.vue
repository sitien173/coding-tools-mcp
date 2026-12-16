<script setup lang="ts">
import { RotateCw } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import StatusPill from "$src/components/ui/StatusPill.vue";
import TextField from "$src/components/ui/TextField.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import type { GlobalGatewayConfigDto } from "$lib/api/global-gateway";
import { isValidPort } from "$lib/validators";

defineProps<{
  config: GlobalGatewayConfigDto;
  tunnelState: string;
  tunnelLabel?: string;
  tunnelOptions: Array<{ value: string; label: string }>;
  frpOptions: Array<{ value: string; label: string }>;
  canForceRestartCloudflare: boolean;
  tunnelActionError: string;
  dirty: boolean;
  saving: boolean;
  busy: boolean;
  loading: boolean;
  checking: boolean;
  loadError: string;
  error: string;
}>();

const emit = defineEmits<{
  "update-config": [patch: Partial<GlobalGatewayConfigDto>];
  save: [];
  "restart-cloudflare": [];
}>();
</script>

<template>
  <GlassCard>
    <div class="section-heading mb-4 flex flex-wrap items-start justify-between gap-3">
      <div>
        <h2 class="text-base font-semibold">Public Tunnel Settings</h2>
        <p class="mt-1 text-xs text-[var(--ui-text-muted)]">All workspaces share the local endpoint; FRP and Cloudflare provide public access.</p>
      </div>
      <StatusPill :status="tunnelState" :label="tunnelLabel" />
    </div>

    <fieldset :disabled="saving || busy || loading || !!loadError" class="grid gap-3">
      <div class="ui-inset p-3">
        <ToggleSwitch
          :model-value="config.enabled"
          label="Enable public connection"
          description="When off, the local MCP service still runs normally without exposing a public endpoint."
          @update:model-value="emit('update-config', { enabled: $event })"
        />
      </div>
      <div class="settings-two-col">
        <TextField
          :model-value="String(config.localPort)"
          label="MCP Local Port"
          :error="error && !isValidPort(config.localPort) ? error : undefined"
          type="number"
          @update:model-value="emit('update-config', { localPort: Number($event) })"
        />
        <SelectField
          :model-value="config.tunnelType"
          label="Public Method"
          :options="tunnelOptions"
          @update:model-value="emit('update-config', { tunnelType: $event })"
        />
      </div>

      <template v-if="config.tunnelType === 'frp'">
        <SelectField
          :model-value="config.frpProfileId"
          label="FRP Profile"
          :options="frpOptions"
          @update:model-value="emit('update-config', { frpProfileId: $event })"
        />
        <TextField
          :model-value="config.frpSubdomain"
          label="Subdomain"
          placeholder="coding-tools"
          @update:model-value="emit('update-config', { frpSubdomain: $event })"
        />
        <template v-if="!config.frpProfileId">
          <div class="settings-two-col">
            <TextField
              :model-value="config.frpServer"
              label="FRP Server"
              placeholder="frp.example.com"
              @update:model-value="emit('update-config', { frpServer: $event })"
            />
            <TextField
              :model-value="String(config.frpServerPort)"
              label="Port"
              :error="error && !isValidPort(config.frpServerPort) ? error : undefined"
              type="number"
              @update:model-value="emit('update-config', { frpServerPort: Number($event) })"
            />
          </div>
          <div class="ui-inset p-3">
            <ToggleSwitch
              :model-value="config.frpTls"
              label="Enable FRP TLS encryption"
              description="For campus or corporate networks that restrict plaintext FRP control ports."
              @update:model-value="emit('update-config', { frpTls: $event })"
            />
          </div>
        </template>
      </template>

      <template v-if="config.tunnelType === 'cloudflare'">
        <div class="ui-banner text-xs leading-5">
          Cloudflare Quick Tunnel assigns a temporary public URL; if it changes, update the `/mcp` URL in your external Connector.
        </div>
        <div class="ui-inset p-3">
          <ToggleSwitch
            :model-value="config.cloudflareHttp2"
            label="Use HTTP/2 protocol (Recommended)"
            description="Enabled by default to establish the tunnel over HTTP/2 and mitigate QUIC packet loss or 1033/502 disconnects."
            @update:model-value="emit('update-config', { cloudflareHttp2: $event })"
          />
        </div>
      </template>

      <div v-if="canForceRestartCloudflare" class="tunnel-action-row ui-inset p-3">
        <div class="min-w-0 flex-1">
          <strong class="text-xs">Cloudflare Tunnel Operations</strong>
          <p class="mt-1 text-xs leading-5 text-[var(--ui-text-muted)]">
            Force-terminates the managed tunnel process to obtain a new temporary public URL without restarting the local MCP service.
          </p>
          <p v-if="tunnelActionError" class="ui-danger mt-2 break-words text-xs" role="alert" aria-live="assertive">
            {{ `Restart failed: ${tunnelActionError}` }}
          </p>
        </div>
        <BaseButton
          variant="secondary"
          :busy="busy"
          :disabled="loading || !!loadError || checking"
          aria-label="Force restart Cloudflare Tunnel"
          @click="emit('restart-cloudflare')"
        >
          <RotateCw v-if="!busy" :size="13" />Force Restart Tunnel
        </BaseButton>
      </div>

      <TextField
        v-if="config.tunnelType === 'none'"
        :model-value="config.publicUrl"
        label="External Public URL (optional)"
        placeholder="https://gateway.example.com"
        @update:model-value="emit('update-config', { publicUrl: $event })"
      />

      <div v-if="config.tunnelType !== 'none'" class="ui-inset p-3">
        <ToggleSwitch
          :model-value="config.useProxy"
          label="Use network proxy"
          description="Use the proxy configured in Network &amp; Tools to connect the public tunnel."
          @update:model-value="emit('update-config', { useProxy: $event })"
        />
      </div>

      <SaveBar :dirty="dirty" :busy="saving" :error="error" label="Save Connection Settings" @save="emit('save')" />
    </fieldset>
  </GlassCard>
</template>

<style scoped>
.section-heading { min-width: 0; }
.tunnel-action-row {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}
.settings-two-col {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: .75rem;
  min-width: 0;
}
@container app-main (max-width: 700px) {
  .settings-two-col { grid-template-columns: 1fr; }
}
@container app-main (max-width: 480px) {
  .tunnel-action-row { align-items: flex-start; flex-wrap: wrap; }
  .tunnel-action-row > button { margin-left: auto; }
}
</style>
