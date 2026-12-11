<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import BaseButton from "$src/components/ui/BaseButton.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import { t } from "$lib/i18n";

interface Mapping {
  tunnel_id: string;
  port: number;
  label: string;
  public_url?: string;
  device_id?: string | null;
  status: string;
  active_connections: number;
  remaining_seconds: number;
  requests: number;
  response_bytes: number;
}

async function configureIncoming(enabled: boolean) {
  if (busy.value) return;
  if (enabled && !incomingPeer.value) {
    error.value = t("settings.portTunnel.selectPairedPeerError");
    return;
  }
  busy.value = true;
  try {
    if (
      enabled &&
      !await ask(
        t("settings.portTunnel.incomingConfirm", {
          device: deviceName(incomingPeer.value),
          minutes: incomingDuration.value,
        }),
        { title: t("settings.portTunnel.incomingTitle"), kind: "warning" },
      )
    ) return;
    await invoke("set_port_tunnel_incoming_policy", {peerId:enabled ? incomingPeer.value : null, minutes:Number(incomingDuration.value), ports:[], dynamicPorts:enabled});
    notice.value = enabled ? t("settings.portTunnel.incomingApprovedNotice") : t("settings.portTunnel.incomingClosedNotice");
    error.value = "";
  } catch (e) { error.value = String(e); }
  finally { busy.value = false; void refresh(); }
}

interface Status {
  enabled: boolean;
  max_minutes: number;
  dynamic_ports: boolean;
  max_active: number;
  allowed_ports: number[];
  public_base: string;
  device_id: string | null;
  peers: { id: string; name: string }[];
  incoming: {
    peer_id: string | null;
    max_minutes: number;
    dynamic_ports: boolean;
    max_active: number;
    allowed_ports: number[];
    leases: { tunnel_id: string; port: number; remaining_seconds: number; active_connections: number }[];
  };
  tunnels: Mapping[];
}

const duration = ref("10");
const target = ref("local");
const incomingPeer = ref("");
const incomingDuration = ref("10");
const status = ref<Status | null>(null);
const error = ref("");
const busy = ref(false);
const notice = ref("");
let timer: ReturnType<typeof setInterval> | undefined;
let disposed = false;
let reading = false;
let loaded = false;
const options = computed(() =>
  [10, 30, 60, 120, 360, 720, 1440].map((minutes) => ({
    value: String(minutes),
    label: minutes < 60
      ? t("settings.portTunnel.durationMinutes", { n: minutes })
      : t("settings.portTunnel.durationHours", { n: minutes / 60 }),
  })),
);
const deviceOptions = computed(() => [
  { value: "local", label: t("settings.portTunnel.localDevice") },
  ...(status.value?.peers ?? []).map((p) => ({ value: p.id, label: p.name })),
]);
const incomingOptions = computed(() => [
  { value: "", label: t("settings.portTunnel.selectPairedOption") },
  ...(status.value?.peers ?? []).map((p) => ({ value: p.id, label: p.name })),
]);
function deviceName(id?: string | null) {
  return id ? status.value?.peers.find((p) => p.id === id)?.name ?? id : t("settings.portTunnel.localDevice");
}

async function refresh() {
  if (busy.value || reading || disposed) return;
  reading = true;
  try {
    const next = await invoke<Status>("get_port_tunnel_status");
    if (disposed || busy.value) return;
    status.value = next;
    if (!loaded) {
      duration.value = String(next.max_minutes);
      target.value = next.device_id ?? "local";
      incomingPeer.value = next.incoming.peer_id ?? "";
      incomingDuration.value = String(next.incoming.max_minutes);
      loaded = true;
    }
    error.value = "";
  } catch (e) {
    if (!disposed && !busy.value) { status.value = null; error.value = String(e); }
  } finally {
    reading = false;
  }
}

async function configure(enabled: boolean) {
  if (busy.value) return;
  busy.value = true;
  try {
    if (
      enabled &&
      !await ask(
        t("settings.portTunnel.outboundConfirm", {
          device: deviceName(target.value === "local" ? null : target.value),
          minutes: duration.value,
        }),
        { title: t("settings.portTunnel.outboundTitle"), kind: "warning" },
      )
    ) return;
    status.value = await invoke<Status>("set_port_tunnel_policy", {
      enabled,
      minutes: Number(duration.value),
      ports: [],
      dynamicPorts: enabled,
      deviceId: enabled && target.value !== "local" ? target.value : null,
    });
    error.value = "";
    notice.value = enabled ? t("settings.portTunnel.outboundApprovedNotice") : t("settings.portTunnel.outboundClosedNotice");
  } catch (e) { error.value = String(e); }
  finally { busy.value = false; void refresh(); }
}

async function close(id: string) {
  if (busy.value) return;
  busy.value = true;
  try {
    status.value = await invoke<Status>("close_port_tunnel", { tunnelId: id });
    notice.value = t("settings.portTunnel.mappingClosedNotice");
    error.value = "";
  } catch (e) { error.value = String(e); }
  finally { busy.value = false; void refresh(); }
}
async function copy(url: string) {
  try { await navigator.clipboard.writeText(url); notice.value = t("settings.portTunnel.linkCopiedNotice"); }
  catch (e) { error.value = String(e); }
}
function remaining(seconds: number) {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor(seconds % 3600 / 60);
  return `${hours ? `${hours}:` : ""}${String(minutes).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}
onMounted(() => { void refresh(); timer = setInterval(() => void refresh(), 1000); });
onBeforeUnmount(() => { disposed = true; clearInterval(timer); });
</script>

<template>
  <div class="ui-inset ui-stack p-3.5">
    <div class="ui-section-heading">
      <div>
        <h3 class="font-semibold">{{ t("settings.portTunnel.title") }}</h3>
        <p>{{ t("settings.portTunnel.desc") }}</p>
      </div>
      <span class="ui-muted text-xs">{{ status?.enabled ? t("settings.portTunnel.authorized") : status ? t("settings.portTunnel.unauthorized") : t("settings.portTunnel.unknownStatus") }}</span>
    </div>
    <p class="ui-muted text-xs break-all">{{ status?.public_base || t("settings.portTunnel.noPublicBase") }}</p>
    <div v-if="error" class="ui-danger text-xs" role="alert">{{ error }}</div>
    <p v-if="notice" class="ui-muted text-xs" role="status">{{ notice }}</p>
    <template v-if="status?.enabled">
      <p class="ui-muted text-xs">{{ t("settings.portTunnel.activeSummary", { device: deviceName(status.device_id), count: status.tunnels.length, max: status.max_active ?? 5, minutes: status.max_minutes }) }}</p>
      <p class="ui-muted text-xs">{{ status.dynamic_ports ? t("settings.portTunnel.dynamicPortsDesc") : t("settings.portTunnel.legacyAllowlistDesc", { ports: status.allowed_ports.join(", ") }) }}</p>
      <div v-for="entry in status.tunnels" :key="entry.tunnel_id" class="ui-inset ui-stack p-3">
        <div class="flex items-center justify-between gap-2">
          <strong class="text-sm">{{ entry.label || t("settings.portTunnel.portFallback", { port: entry.port }) }}</strong>
          <span class="font-mono text-xs tabular-nums">{{ remaining(entry.remaining_seconds) }}</span>
        </div>
        <p class="ui-muted text-xs">{{ t("settings.portTunnel.entryStats", { device: deviceName(entry.device_id), port: entry.port, status: entry.status === "connecting" ? t("settings.portTunnel.statusConnecting") : t("settings.portTunnel.statusActive"), conns: entry.active_connections, requests: entry.requests, bytes: entry.response_bytes }) }}</p>
        <div class="flex flex-wrap gap-2">
          <BaseButton v-if="entry.public_url" size="sm" variant="secondary" @click="copy(entry.public_url)">{{ t("settings.portTunnel.copyLink") }}</BaseButton>
          <BaseButton size="sm" variant="secondary" :disabled="busy" @click="close(entry.tunnel_id)">{{ t("settings.portTunnel.closeMapping") }}</BaseButton>
        </div>
      </div>
      <p v-if="!status.tunnels.length" class="ui-muted text-xs">{{ t("settings.portTunnel.noActiveMappings") }}</p>
      <BaseButton variant="danger" :disabled="busy" @click="configure(false)">{{ t("settings.portTunnel.revokeAll") }}</BaseButton>
    </template>
    <template v-else>
      <SelectField v-model="target" :label="t('settings.portTunnel.targetDevice')" :options="deviceOptions" :disabled="busy || !status" />
      <p class="ui-muted text-xs">{{ t("settings.portTunnel.targetHint") }}</p>
      <SelectField v-model="duration" :label="t('settings.portTunnel.maxDurationLabel')" :options="options" :disabled="busy || !status" />
      <BaseButton :disabled="busy || !status" @click="configure(true)">{{ t("settings.portTunnel.enableGrant") }}</BaseButton>
      <BaseButton v-if="!status" variant="secondary" :disabled="busy" @click="configure(false)">{{ t("settings.portTunnel.revokeAny") }}</BaseButton>
    </template>
    <div class="ui-inset ui-stack p-3">
      <div class="ui-section-heading">
        <div><h3 class="font-semibold">{{ t("settings.portTunnel.incomingSectionTitle") }}</h3><p>{{ t("settings.portTunnel.incomingSectionDesc") }}</p></div>
        <span class="ui-muted text-xs">{{ status?.incoming.peer_id ? t("settings.portTunnel.authorized") : t("settings.portTunnel.unauthorized") }}</span>
      </div>
      <template v-if="status?.incoming.peer_id">
        <p class="ui-muted text-xs">{{ t("settings.portTunnel.incomingActiveSummary", { device: deviceName(status.incoming.peer_id), mode: status.incoming.dynamic_ports ? t("settings.portTunnel.dynamicPortsTag") : t("settings.portTunnel.legacyPortsTag", { ports: status.incoming.allowed_ports.join(", ") }), count: status.incoming.leases.length, max: status.incoming.max_active ?? 5, minutes: status.incoming.max_minutes }) }}</p>
        <div v-for="lease in status.incoming.leases" :key="lease.tunnel_id" class="flex items-center justify-between gap-2 text-xs">
          <span>{{ t("settings.portTunnel.leaseRow", { port: lease.port, conns: lease.active_connections }) }}</span>
          <span class="font-mono tabular-nums">{{ remaining(lease.remaining_seconds) }}</span>
        </div>
        <BaseButton variant="danger" :disabled="busy" @click="configureIncoming(false)">{{ t("settings.portTunnel.revokeIncoming") }}</BaseButton>
      </template>
      <template v-else>
        <SelectField v-model="incomingPeer" :label="t('settings.portTunnel.sourceDevice')" :options="incomingOptions" :disabled="busy || !status" />
        <p class="ui-muted text-xs">{{ t("settings.portTunnel.incomingHint") }}</p>
        <SelectField v-model="incomingDuration" :label="t('settings.portTunnel.incomingDurationLabel')" :options="options" :disabled="busy || !status" />
        <BaseButton :disabled="busy || !status || !incomingPeer" @click="configureIncoming(true)">{{ t("settings.portTunnel.approveIncoming") }}</BaseButton>
        <BaseButton v-if="!status" variant="secondary" :disabled="busy" @click="configureIncoming(false)">{{ t("settings.portTunnel.revokeAnyIncoming") }}</BaseButton>
      </template>
    </div>
    <p class="ui-muted text-xs">{{ t("settings.portTunnel.sandboxWarning") }}</p>
  </div>
</template>
