<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import BaseButton from "$src/components/ui/BaseButton.vue";
import SelectField from "$src/components/ui/SelectField.vue";

interface Mapping {
  tunnel_id: string;
  port: number;
  label: string;
  public_url?: string;
  status: string;
  active_connections: number;
  remaining_seconds: number;
  requests: number;
  response_bytes: number;
}

interface Status {
  enabled: boolean;
  max_minutes: number;
  dynamic_ports: boolean;
  max_active: number;
  allowed_ports: number[];
  public_base: string;
  tunnels: Mapping[];
}

const duration = ref("10");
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
      ? `${minutes} min`
      : `${minutes / 60} hr`,
  })),
);
async function refresh() {
  if (busy.value || reading || disposed) return;
  reading = true;
  try {
    const next = await invoke<Status>("get_port_tunnel_status");
    if (disposed || busy.value) return;
    status.value = next;
    if (!loaded) {
      duration.value = String(next.max_minutes);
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
        `Allow authenticated AI clients to choose dev HTTP ports on this device and share them temporarily via the current HTTPS URL? Up to 5 active tunnels, default 10 min (capped at selected max), max ${duration.value} min each. Anyone with the link can access the service; common sensitive ports are blocked, though sensitive services on arbitrary ports cannot be identified.`,
        { title: "Allow AI Dynamic Port Tunneling", kind: "warning" },
      )
    ) return;
    status.value = await invoke<Status>("set_port_tunnel_policy", {
      enabled,
      minutes: Number(duration.value),
      ports: [],
      dynamicPorts: enabled,
    });
    error.value = "";
    notice.value = enabled ? "Authorized; waiting for AI to create a mapping" : "All temporary mappings closed";
  } catch (e) { error.value = String(e); }
  finally { busy.value = false; void refresh(); }
}

async function close(id: string) {
  if (busy.value) return;
  busy.value = true;
  try {
    status.value = await invoke<Status>("close_port_tunnel", { tunnelId: id });
    notice.value = "Mapping closed";
    error.value = "";
  } catch (e) { error.value = String(e); }
  finally { busy.value = false; void refresh(); }
}
async function copy(url: string) {
  try { await navigator.clipboard.writeText(url); notice.value = "Temporary access link copied"; }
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
        <h3 class="font-semibold">Temporary Port Tunneling</h3>
        <p>Reuses the unified public URL without creating extra Cloudflare / FRP tunnels. Closes automatically on restart.</p>
      </div>
      <span class="ui-muted text-xs">{{ status?.enabled ? 'Authorized' : status ? 'Not authorized' : 'Status unknown' }}</span>
    </div>
    <p class="ui-muted text-xs break-all">{{ status?.public_base || 'No HTTPS public URL available yet, or gateway is not synced' }}</p>
    <div v-if="error" class="ui-danger text-xs" role="alert">{{ error }}</div>
    <p v-if="notice" class="ui-muted text-xs" role="status">{{ notice }}</p>
    <template v-if="status?.enabled">
      <p class="ui-muted text-xs">{{ `${status.tunnels.length}/${status.max_active ?? 5} mappings · max ${status.max_minutes} min each` }}</p>
      <p class="ui-muted text-xs">{{ status.dynamic_ports ? 'AI can create, close, and switch dev ports automatically; slots are freed on expiry and new mappings use new URLs.' : `Legacy allowlist grant: ${status.allowed_ports.join(", ")}. Revoke and re-enable to use dynamic ports.` }}</p>
      <div v-for="entry in status.tunnels" :key="entry.tunnel_id" class="ui-inset ui-stack p-3">
        <div class="flex items-center justify-between gap-2">
          <strong class="text-sm">{{ entry.label || `Port ${entry.port}` }}</strong>
          <span class="font-mono text-xs tabular-nums">{{ remaining(entry.remaining_seconds) }}</span>
        </div>
        <p class="ui-muted text-xs">{{ `Port ${entry.port} · ${'Active'} · ${entry.active_connections} connections · ${entry.requests} requests · ${entry.response_bytes} B HTTP response` }}</p>
        <div class="flex flex-wrap gap-2">
          <BaseButton v-if="entry.public_url" size="sm" variant="secondary" @click="copy(entry.public_url)">Copy Access Link</BaseButton>
          <BaseButton size="sm" variant="secondary" :disabled="busy" @click="close(entry.tunnel_id)">Close Mapping</BaseButton>
        </div>
      </div>
      <p v-if="!status.tunnels.length" class="ui-muted text-xs">No active mappings.</p>
      <BaseButton variant="danger" :disabled="busy" @click="configure(false)">{{ 'Revoke & Close All' }}</BaseButton>
    </template>
    <template v-else>
      <p class="ui-muted text-xs">No port entry needed. AI automatically picks dev HTTP ports; max 5 concurrent tunnels, common sensitive ports are blocked.</p>
      <SelectField v-model="duration" label="Max Per-Tunnel Duration (default 10 min)" :options="options" :disabled="busy || !status" />
      <BaseButton :disabled="busy || !status" @click="configure(true)">Enable Port Tunneling Grant</BaseButton>
      <BaseButton v-if="!status" variant="secondary" :disabled="busy" @click="configure(false)">Revoke Any Existing Grant</BaseButton>
    </template>
    <p class="ui-muted text-xs">The link itself is the access credential. To prevent same-origin privilege escalation, preview pages run in an isolated browser sandbox without passing Cookies, Authorization, or gateway sessions.</p>
  </div>
</template>
