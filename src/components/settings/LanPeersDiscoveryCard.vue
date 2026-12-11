<script setup lang="ts">
import { Edit3, Link2, Monitor, Radar, RefreshCw, Search, Trash2 } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import ModalDialog from "$src/components/ui/ModalDialog.vue";
import StatusPill from "$src/components/ui/StatusPill.vue";
import TextField from "$src/components/ui/TextField.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import type { DiscoveredPeerDto, PairedPeerStatusDto } from "$lib/api/lan-peers";
import { formatPlatformLabel } from "$lib/lan/use-lan-peers";
import { t } from "$lib/i18n";

defineProps<{
  discoveredPeers: DiscoveredPeerDto[];
  pairedPeers: PairedPeerStatusDto[];
  scanning: boolean;
  probing: boolean;
  probeHost: string;
  probePort: string;
  probeError: string;
  peerActionId: string | null;
  pairingModalOpen: boolean;
  pairingTarget: {
    deviceName: string;
    host: string;
    port: number;
    os: string;
    fingerprint: string;
  } | null;
  pinInput: string;
  pairError: string;
  pairingBusy: boolean;
  renameModalOpen: boolean;
  renamingBusy: boolean;
  renameInput: string;
}>();

const emit = defineEmits<{
  scan: [];
  "update:probeHost": [value: string];
  "update:probePort": [value: string];
  probe: [];
  "open-pair": [peer: DiscoveredPeerDto];
  "close-pair": [];
  "update:pinInput": [value: string];
  "submit-pair": [];
  "toggle-peer": [peer: PairedPeerStatusDto, enabled: boolean];
  "open-rename": [peer: PairedPeerStatusDto];
  "close-rename": [];
  "update:renameInput": [value: string];
  "submit-rename": [];
  unpair: [peer: PairedPeerStatusDto];
}>();
</script>

<template>
  <GlassCard>
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h2 class="text-base font-semibold">{{ t("lan.discovery.title") }}</h2>
        <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
          {{ t("lan.discovery.subtitle", { platforms: "macOS / Windows / Linux" }) }}
        </p>
      </div>
      <BaseButton variant="secondary" size="sm" :busy="scanning" @click="emit('scan')">
        <RefreshCw v-if="!scanning" :size="13" />{{ t("lan.discovery.scanButton") }}
      </BaseButton>
    </div>

    <!-- Nearby Unpaired LAN Devices -->
    <div class="mt-4">
      <div class="flex items-center gap-1.5 text-xs font-semibold text-[var(--ui-text-secondary)]">
        <Radar :size="14" class="text-[var(--ui-accent)]" />
        <span>{{ t("lan.discovery.unpairedHeading", { count: discoveredPeers.length }) }}</span>
      </div>

      <div v-if="discoveredPeers.length" class="mt-2 grid gap-2">
        <div
          v-for="peer in discoveredPeers"
          :key="peer.deviceId"
          class="ui-inset flex flex-wrap items-center justify-between gap-3 p-3"
        >
          <div class="min-w-0">
            <div class="flex flex-wrap items-center gap-2">
              <strong class="text-sm">{{ peer.deviceName }}</strong>
              <span class="rounded-full border border-[var(--ui-line)] px-2 py-0.5 text-[11px] text-[var(--ui-text-secondary)]">
                {{ formatPlatformLabel(peer.os, peer.arch) }}
              </span>
            </div>
            <p class="mt-1 font-mono text-xs text-[var(--ui-text-muted)]">
              {{ peer.host }}:{{ peer.port }} · {{ t("lan.discovery.fingerprintPrefix", { value: peer.fingerprint }) }}
            </p>
          </div>
          <BaseButton size="sm" @click="emit('open-pair', peer)">
            <Link2 :size="13" />{{ t("lan.discovery.connectWithPin") }}
          </BaseButton>
        </div>
      </div>
      <p v-else class="mt-2 rounded-[var(--ui-radius-row)] border border-dashed border-[var(--ui-line)] p-3 text-xs text-[var(--ui-text-muted)]">
        {{ t("lan.discovery.emptyUnpaired") }}
      </p>

      <!-- Manual IP:Port Fallback (Especially helpful when Windows Public Network Firewall blocks UDP) -->
      <details class="ui-disclosure mt-2.5">
        <summary>{{ t("lan.discovery.probeSummary") }} <span class="ui-muted">{{ t("lan.discovery.probeSummaryHint") }}</span></summary>
        <div class="ui-disclosure-body">
          <div class="grid gap-2 sm:grid-cols-[1fr_130px_auto] sm:items-end">
            <TextField
              :model-value="probeHost"
              :label="t('lan.discovery.probeHostLabel')"
              :placeholder="t('lan.discovery.probeHostPlaceholder')"
              :error="probeError"
              @update:model-value="emit('update:probeHost', $event)"
            />
            <TextField
              :model-value="probePort"
              :label="t('lan.discovery.probePortLabel')"
              placeholder="28765"
              @update:model-value="emit('update:probePort', $event)"
            />
            <BaseButton variant="secondary" :busy="probing" @click="emit('probe')">
              <Search v-if="!probing" :size="13" />{{ t("lan.discovery.probeButton") }}
            </BaseButton>
          </div>
        </div>
      </details>
    </div>

    <!-- Paired Devices List -->
    <div class="mt-5 border-t border-[var(--ui-line)] pt-4">
      <div class="flex items-center justify-between gap-2">
        <div class="flex items-center gap-1.5 text-xs font-semibold text-[var(--ui-text-secondary)]">
          <Monitor :size="14" class="text-[var(--ui-accent)]" />
          <span>{{ t("lan.discovery.pairedHeading", { count: pairedPeers.length }) }}</span>
        </div>
      </div>

      <div v-if="pairedPeers.length" class="mt-2.5 grid gap-2.5">
        <div
          v-for="peer in pairedPeers"
          :key="peer.deviceId"
          class="ui-inset p-3.5"
        >
          <div class="flex flex-wrap items-start justify-between gap-3">
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2">
                <strong class="text-sm">{{ peer.deviceName }}</strong>
                <StatusPill
                  :status="!peer.enabled ? 'paused' : peer.online ? 'healthy' : 'stopped'"
                  :label="!peer.enabled ? t('lan.discovery.statusPaused') : peer.online ? t('lan.discovery.statusOnline') : t('lan.discovery.statusOffline')"
                />
                <span class="rounded-full border border-[var(--ui-line)] px-2 py-0.5 text-[11px] text-[var(--ui-text-secondary)]">
                  {{ formatPlatformLabel(peer.os, peer.arch) }}
                </span>
                <span
                  v-if="peer.online && peer.latencyMs !== null"
                  class="font-mono text-[11px] text-[var(--ui-success)]"
                >
                  {{ peer.latencyMs }} ms
                </span>
              </div>

              <p class="mt-1.5 font-mono text-xs text-[var(--ui-text-muted)] break-all">
                ID: {{ peer.deviceId }} · {{ peer.host }}:{{ peer.port }} · {{ t("lan.discovery.fingerprintPrefix", { value: peer.fingerprint }) }}
              </p>

              <div class="mt-1.5 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-[var(--ui-text-secondary)]">
                <span>{{ t("lan.discovery.sharedWorkspacesBefore") }}<strong>{{ peer.workspaceCount }}</strong>{{ t("lan.discovery.sharedWorkspacesAfter") }}</span>
                <span>•</span>
                <span>{{ t("lan.discovery.peerTrust", { level: peer.trustLevel === "readonly" ? t("lan.discovery.trustReadonly") : t("lan.discovery.trustFull") }) }}</span>
                <template v-if="peer.computerUseSupported">
                  <span>•</span>
                  <span>
                    {{ t("lan.discovery.screenControl", { state: peer.computerUseEnabled ? t("lan.discovery.screenReady") : t("lan.discovery.screenOff") }) }}
                  </span>
                </template>
              </div>

              <p v-if="!peer.online && peer.enabled && peer.lastError" class="mt-1 text-xs text-[var(--ui-text-muted)]">
                {{ t("lan.discovery.statusDetail", { error: peer.lastError }) }}
              </p>
            </div>

            <div class="flex flex-wrap items-center gap-2 shrink-0">
              <ToggleSwitch
                :model-value="peer.enabled"
                :label="t('lan.discovery.enablePeerLabel', { name: peer.deviceName })"
                :disabled="peerActionId === peer.deviceId"
                @update:model-value="emit('toggle-peer', peer, $event)"
              />
              <BaseButton
                variant="ghost"
                size="sm"
                :title="t('lan.discovery.renameTitle')"
                :disabled="peerActionId === peer.deviceId"
                @click="emit('open-rename', peer)"
              >
                <Edit3 :size="13" />{{ t("lan.discovery.renameButton") }}
              </BaseButton>
              <BaseButton
                variant="ghost"
                size="sm"
                :title="t('lan.discovery.unpairTitle')"
                :disabled="peerActionId === peer.deviceId"
                @click="emit('unpair', peer)"
              >
                <Trash2 :size="13" class="text-[var(--ui-danger)]" />{{ t("lan.discovery.unpairButton") }}
              </BaseButton>
            </div>
          </div>
        </div>
      </div>

      <p v-else class="mt-2.5 text-xs text-[var(--ui-text-muted)]">
        {{ t("lan.discovery.emptyPaired") }}
      </p>
    </div>

    <!-- Enter 6-Digit Pairing Code Modal -->
    <ModalDialog
      :open="pairingModalOpen"
      :title="pairingTarget ? t('lan.discovery.pairModalTitle', { name: pairingTarget.deviceName }) : t('lan.discovery.pairModalTitleFallback')"
      :description="pairingTarget ? t('lan.discovery.pairModalDesc', { host: pairingTarget.host, port: pairingTarget.port, fingerprint: pairingTarget.fingerprint }) : ''"
      :dismissible="!pairingBusy"
      @close="emit('close-pair')"
    >
      <form class="ui-stack" @submit.prevent="emit('submit-pair')">
        <TextField
          :model-value="pinInput"
          :label="t('lan.discovery.pinLabel')"
          :placeholder="t('lan.discovery.pinPlaceholder')"
          :error="pairError"
          :disabled="pairingBusy"
          @update:model-value="emit('update:pinInput', $event)"
        />
        <div class="flex justify-end gap-2 mt-2">
          <BaseButton type="button" variant="ghost" :disabled="pairingBusy" @click="emit('close-pair')">
            {{ t("common.cancel") }}
          </BaseButton>
          <BaseButton type="submit" :busy="pairingBusy">
            {{ t("lan.discovery.pairSubmit") }}
          </BaseButton>
        </div>
      </form>
    </ModalDialog>

    <!-- Rename Peer Alias Modal -->
    <ModalDialog
      :open="renameModalOpen"
      :title="t('lan.discovery.renameModalTitle')"
      :description="t('lan.discovery.renameModalDesc')"
      :dismissible="!renamingBusy"
      @close="emit('close-rename')"
    >
      <form class="ui-stack" @submit.prevent="emit('submit-rename')">
        <TextField
          :model-value="renameInput"
          :label="t('lan.discovery.renameInputLabel')"
          :placeholder="t('lan.discovery.renameInputPlaceholder')"
          :disabled="renamingBusy"
          @update:model-value="emit('update:renameInput', $event)"
        />
        <div class="mt-2 flex justify-end gap-2">
          <BaseButton type="button" variant="ghost" :disabled="renamingBusy" @click="emit('close-rename')">{{ t("common.cancel") }}</BaseButton>
          <BaseButton type="submit" :busy="renamingBusy" :disabled="renamingBusy || !renameInput.trim()">{{ t("lan.discovery.renameSubmit") }}</BaseButton>
        </div>
      </form>
    </ModalDialog>
  </GlassCard>
</template>
