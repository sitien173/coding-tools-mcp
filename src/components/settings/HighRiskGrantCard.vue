<script setup lang="ts">
import { computed, onMounted, onBeforeUnmount, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import BaseButton from "$src/components/ui/BaseButton.vue";
import SelectField from "$src/components/ui/SelectField.vue";

interface GrantStatus {
  active: boolean;
  remaining_ms: number;
}

const options = computed(() =>
  [1, 3, 5, 10].map((minutes) => ({
    value: String(minutes),
    label: `${minutes} min`,
  })),
);
const duration = ref("1");
const status = ref<GrantStatus | null>(null);
const busy = ref(false);
const error = ref("");
let timer: ReturnType<typeof setInterval> | undefined;
let disposed = false;
let reading = false;

async function refresh() {
  if (busy.value || reading || disposed) return;
  reading = true;
  try {
    const result = await invoke<GrantStatus>("get_high_risk_grant");
    if (!disposed && !busy.value) { status.value = result; error.value = ""; }
  } catch (e) {
    if (!disposed && !busy.value) { status.value = null; error.value = String(e); }
  } finally {
    reading = false;
  }
}

async function enable() {
  if (busy.value || status.value?.active !== false) return;
  busy.value = true;
  try {
    const minutes = Number(duration.value);
    if (!await ask(`Allow connected AI clients on this device to run policy-permitted high-risk commands for ${minutes} min? This does not expand workspace scope, and completed actions cannot be undone.`, { title: "Temporary High-Risk Command Grant", kind: "warning" })) return;
    status.value = await invoke<GrantStatus>("enable_high_risk_grant", { minutes });
    error.value = "";
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
    void refresh();
  }
}

async function revoke() {
  if (busy.value) return;
  busy.value = true;
  try {
    status.value = await invoke<GrantStatus>("revoke_high_risk_grant");
    error.value = "";
  } catch (e) {
    error.value = String(e);
  } finally {
    busy.value = false;
    void refresh();
  }
}

function countdown(ms: number) {
  const seconds = Math.ceil(ms / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

onMounted(() => {
  void refresh();
  timer = setInterval(() => void refresh(), 1000);
});
onBeforeUnmount(() => {
  disposed = true;
  clearInterval(timer);
});
</script>

<template>
  <div class="ui-inset ui-stack p-3.5">
    <div class="ui-section-heading">
      <div>
        <h3 class="font-semibold">Temporary High-Risk Command Grant</h3>
        <p>Applies only to this device; independent of command permission mode. Expires automatically or on restart.</p>
      </div>
      <strong v-if="status?.active" class="font-mono text-sm tabular-nums">{{ countdown(status.remaining_ms) }}</strong>
      <span v-else class="ui-muted text-xs">{{ status ? 'Not authorized' : 'Status unknown' }}</span>
    </div>
    <p class="ui-muted text-xs">Recognized high-risk commands such as recursive delete or forced Git operations require a local temporary grant. This is not an OS sandbox and does not grant host shell access.</p>
    <div v-if="error" class="ui-danger text-xs" role="alert">{{ error }}</div>
    <template v-if="status?.active">
      <BaseButton variant="secondary" :disabled="busy" @click="revoke">Revoke Grant Now</BaseButton>
    </template>
    <template v-else>
      <SelectField v-model="duration" label="Grant Duration" :options="options" :disabled="busy || !status" />
      <BaseButton :disabled="busy || !status" @click="enable">Enable Temporary Grant</BaseButton>
      <BaseButton v-if="!status" variant="secondary" :disabled="busy" @click="revoke">Revoke Any Existing Grant</BaseButton>
    </template>
  </div>
</template>
