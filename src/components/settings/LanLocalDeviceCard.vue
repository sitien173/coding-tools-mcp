<script setup lang="ts">
import { computed } from "vue";
import { Check, Copy, KeyRound, Laptop, ShieldCheck, X } from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import StatusPill from "$src/components/ui/StatusPill.vue";
import TextAreaField from "$src/components/ui/TextAreaField.vue";
import TextField from "$src/components/ui/TextField.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import type { LocalDeviceDto, PairingPinDto } from "$lib/api/lan-peers";
import type { WorkspaceProfile } from "$lib/types";
import { formatPlatformLabel, type LanDraftForm } from "$lib/lan/use-lan-peers";
import { t } from "$lib/i18n";

defineProps<{
  localDevice: LocalDeviceDto | null;
  mcpRunning: boolean;
  onlinePeerCount: number;
  pairedTotalCount: number;
  draft: LanDraftForm;
  workspaces: WorkspaceProfile[];
  dirty: boolean;
  saving: boolean;
  saveError: string;
  activePin: PairingPinDto | null;
  pinCountdownSec: number;
  pinBusy: boolean;
  copiedKey: string | null;
}>();

const emit = defineEmits<{
  "update-draft": [patch: Partial<LanDraftForm>];
  save: [];
  "generate-pin": [];
  "revoke-pin": [];
  "toggle-workspace": [workspaceId: string, checked: boolean];
  "copy-text": [text: string, key: string, label: string];
}>();

const shareModeOptions = computed(() => [
  { value: "all", label: t("lan.local.shareAll") },
  { value: "selected", label: t("lan.local.shareSelected") },
]);

const trustLevelOptions = computed(() => [
  { value: "full", label: t("lan.local.trustFull") },
  { value: "readonly", label: t("lan.local.trustReadonly") },
]);

function spacedPin(pin: string): string {
  return pin.split("").join(" ");
}

function formatAddressList(device: LocalDeviceDto): string {
  return device.addresses.map((ip) => `${ip}:${device.mcpPort}`).join(" · ");
}
</script>

<template>
  <GlassCard>
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div class="flex min-w-0 items-center gap-3">
        <div class="grid h-11 w-11 shrink-0 place-items-center rounded-[var(--ui-radius-row)] bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]">
          <Laptop :size="20" />
        </div>
        <div class="min-w-0">
          <div class="flex flex-wrap items-center gap-2">
            <h2 class="text-base font-semibold">{{ t("lan.local.title") }}</h2>
            <StatusPill
              :status="draft.enabled ? (mcpRunning ? 'running' : 'warning') : 'stopped'"
              :label="draft.enabled ? (mcpRunning ? t('lan.local.statusOnline', { online: onlinePeerCount, total: pairedTotalCount }) : t('lan.local.statusWaitMcp')) : t('lan.local.statusDisabled')"
            />
          </div>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
            {{ t("lan.local.subtitle", { platforms: "macOS / Windows / Linux" }) }}
          </p>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <BaseButton
          v-if="!activePin"
          variant="secondary"
          size="sm"
          :busy="pinBusy"
          @click="emit('generate-pin')"
        >
          <KeyRound v-if="!pinBusy" :size="14" />{{ t("lan.local.generatePin") }}
        </BaseButton>
        <BaseButton
          v-else
          variant="ghost"
          size="sm"
          :busy="pinBusy"
          @click="emit('revoke-pin')"
        >
          <X v-if="!pinBusy" :size="14" />{{ t("lan.local.revokePin") }}
        </BaseButton>
      </div>
    </div>

    <!-- Active 6-digit Pairing Code Banner -->
    <div
      v-if="activePin && pinCountdownSec > 0"
      class="mt-4 rounded-[var(--ui-radius-row)] border border-[var(--ui-accent)] bg-[var(--ui-accent-soft)]/55 p-4"
      role="region"
      :aria-label="t('lan.local.activePinAria')"
    >
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <span class="text-xs font-medium text-[var(--ui-accent)]">
            {{ t("lan.local.activePinHeader", { seconds: pinCountdownSec, attempts: activePin.remainingAttempts }) }}
          </span>
          <div class="mt-1.5 font-mono text-2xl font-bold tracking-[0.22em] text-[var(--ui-text)]">
            {{ spacedPin(activePin.pin) }}
          </div>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
            {{ t("lan.local.activePinHint") }}
          </p>
        </div>
        <BaseButton
          variant="secondary"
          size="sm"
          @click="emit('copy-text', activePin.pin, 'active-pin', t('lan.local.copyPinSubject'))"
        >
          <Check v-if="copiedKey === 'active-pin'" :size="13" class="text-[var(--ui-success)]" />
          <Copy v-else :size="13" />
          {{ copiedKey === "active-pin" ? t("common.copied") : t("lan.local.copyPin") }}
        </BaseButton>
      </div>
    </div>

    <!-- Local Device Identity & Local Agent Direct Endpoint Summary -->
    <div v-if="localDevice" class="mt-4 grid gap-2 sm:grid-cols-2">
      <div class="ui-inset p-3">
        <div class="flex items-center justify-between gap-2">
          <span class="text-xs text-[var(--ui-text-muted)]">{{ t("lan.local.deviceIdentityTitle", { platform: formatPlatformLabel(localDevice.os, localDevice.arch) }) }}</span>
          <button
            type="button"
            class="inline-flex shrink-0 whitespace-nowrap items-center gap-1 text-xs text-[var(--ui-text-muted)] hover:text-[var(--ui-text)]"
            @click="emit('copy-text', localDevice.deviceId, 'device-id', t('lan.local.copyDeviceIdSubject'))"
          >
            <Check v-if="copiedKey === 'device-id'" :size="12" class="text-[var(--ui-success)]" />
            <Copy v-else :size="12" />
            {{ t("lan.local.copyId") }}
          </button>
        </div>
        <code class="mt-1 block break-all text-xs font-semibold">{{ localDevice.deviceId }}</code>
        <span class="mt-1 flex items-center gap-1 text-[11px] text-[var(--ui-text-muted)]">
          <ShieldCheck :size="12" class="text-[var(--ui-success)]" />
          {{ t("lan.local.fingerprint", { value: localDevice.fingerprint }) }}
        </span>
      </div>

      <div class="ui-inset p-3">
        <div class="flex items-center justify-between gap-2">
          <span class="text-xs text-[var(--ui-text-muted)]">{{ t("lan.local.lanAddressesTitle", { port: localDevice.mcpPort }) }}</span>
          <button
            v-if="localDevice.addresses.length"
            type="button"
            class="inline-flex shrink-0 whitespace-nowrap items-center gap-1 text-xs text-[var(--ui-text-muted)] hover:text-[var(--ui-text)]"
            @click="emit('copy-text', `${localDevice.addresses[0]}:${localDevice.mcpPort}`, 'lan-addr', t('lan.local.copyAddressSubject'))"
          >
            <Check v-if="copiedKey === 'lan-addr'" :size="12" class="text-[var(--ui-success)]" />
            <Copy v-else :size="12" />
            {{ t("lan.local.copyAddress") }}
          </button>
        </div>
        <code v-if="localDevice.addresses.length" class="mt-1 block break-all text-xs">
          {{ formatAddressList(localDevice) }}
        </code>
        <span v-else class="mt-1 block text-xs text-[var(--ui-text-muted)]">{{ t("lan.local.noAddresses") }}</span>
        <span v-if="draft.enabled && !mcpRunning" class="mt-1 block text-[11px] text-[var(--ui-warning)]">
          {{ t("lan.local.startMcpHint") }}
        </span>
      </div>

      <div class="ui-inset p-3 sm:col-span-2">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div class="min-w-0">
            <span class="text-xs text-[var(--ui-text-muted)]">
              {{ t("lan.local.agentEndpointTitle", { status: (draft.allowLocalNoauth || localDevice.authType === "noauth") ? t("lan.local.agentNoauthActive") : t("lan.local.agentAuthRequired") }) }}
            </span>
            <code class="mt-1 block break-all text-xs">{{ localDevice.localAgentEndpoint }}</code>
          </div>
          <BaseButton
            variant="ghost"
            size="sm"
            @click="emit('copy-text', localDevice.localAgentEndpoint, 'local-agent-url', t('lan.local.copyAgentSubject'))"
          >
            <Check v-if="copiedKey === 'local-agent-url'" :size="13" class="text-[var(--ui-success)]" />
            <Copy v-else :size="13" />
            {{ copiedKey === "local-agent-url" ? t("common.copied") : t("lan.local.copyAgentUrl") }}
          </BaseButton>
        </div>
      </div>
    </div>

    <!-- Editable Federation Policy -->
    <div class="mt-4 ui-stack">
      <ToggleSwitch
        :model-value="draft.enabled"
        :label="t('lan.local.enableLabel')"
        :description="t('lan.local.enableDesc')"
        @update:model-value="emit('update-draft', { enabled: $event })"
      />

      <ToggleSwitch
        :model-value="draft.allowLocalNoauth"
        :label="t('lan.local.allowLocalNoauthLabel')"
        :description="t('lan.local.allowLocalNoauthDesc')"
        @update:model-value="emit('update-draft', { allowLocalNoauth: $event })"
      />

      <div class="ui-two-col">
        <TextField
          :model-value="draft.deviceName"
          :label="t('lan.local.deviceNameLabel')"
          :placeholder="t('lan.local.deviceNamePlaceholder')"
          @update:model-value="emit('update-draft', { deviceName: $event })"
        />
        <SelectField
          :model-value="draft.trustLevel"
          :label="t('lan.local.trustLevelLabel')"
          :options="trustLevelOptions"
          @update:model-value="emit('update-draft', { trustLevel: $event })"
        />
      </div>

      <SelectField
        :model-value="draft.shareMode"
        :label="t('lan.local.shareModeLabel')"
        :options="shareModeOptions"
        @update:model-value="emit('update-draft', { shareMode: $event })"
      />

      <div v-if="draft.shareMode === 'selected'" class="ui-inset p-3 space-y-2">
        <span class="block text-xs font-medium text-[var(--ui-text-secondary)]">{{ t("lan.local.selectedWorkspacesTitle") }}</span>
        <p v-if="!workspaces.length" class="text-xs text-[var(--ui-text-muted)]">{{ t("lan.local.noWorkspaces") }}</p>
        <label
          v-for="ws in workspaces"
          :key="ws.id"
          class="ui-checkbox-row text-xs"
        >
          <input
            type="checkbox"
            :checked="draft.sharedWorkspaceIds.includes(ws.id)"
            @change="emit('toggle-workspace', ws.id, ($event.target as HTMLInputElement).checked)"
          />
          <span class="font-medium">{{ ws.name }}</span>
          <code class="text-[11px] text-[var(--ui-text-muted)] truncate">{{ ws.path }}</code>
        </label>
      </div>

      <details class="ui-disclosure">
        <summary>
          {{ t("lan.local.extraSubnetsSummary") }} <span class="ui-muted">EasyTier / Tailscale / ZeroTier / WireGuard / {{ t("lan.local.vlanTag") }}</span>
        </summary>
        <div class="ui-disclosure-body">
          <TextAreaField
            :model-value="draft.extraSubnetsText"
            :label="t('lan.local.extraSubnetsLabel')"
            placeholder="10.144.144.0/24&#10;192.168.2.0/24&#10;10.144.144.2:28765"
            :rows="3"
            mono
            @update:model-value="emit('update-draft', { extraSubnetsText: $event })"
          />
          <p class="text-xs text-[var(--ui-text-muted)]">
            {{ t("lan.local.extraSubnetsHintBefore") }}<code>10.144.144.0/24</code>, <code>10.126.126.0/24</code>, <code>198.18.0.0/15</code>{{ t("lan.local.extraSubnetsHintMid1") }}<code>100.64.0.0/10</code>{{ t("lan.local.extraSubnetsHintMid2") }}<code>192.168.2.0/24</code>{{ t("lan.local.extraSubnetsHintAfter") }}
          </p>
        </div>
      </details>

      <ToggleSwitch
        v-if="localDevice?.computerUseSupported"
        :model-value="draft.allowComputerUse"
        :label="t('lan.local.allowComputerUseLabel')"
        :description="t('lan.local.allowComputerUseDesc')"
        @update:model-value="emit('update-draft', { allowComputerUse: $event })"
      />

      <SaveBar :dirty="dirty" :busy="saving" :error="saveError" @save="emit('save')" />
    </div>
  </GlassCard>
</template>
