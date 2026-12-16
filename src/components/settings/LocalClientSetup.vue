<script setup lang="ts">
import { computed, ref } from "vue";
import { configureLocalHarness, detectLocalHarnesses, type LocalHarnessPlan } from "$lib/api/upstream-mcp";
import { prepareGeminiLocalBridge } from "$lib/api/global-gateway";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import { showToast } from "$lib/stores/toast";

const props = defineProps<{ running: boolean; endpoint: string }>();
const emit = defineEmits<{ "open-backups": [] }>();
const plans = ref<LocalHarnessPlan[]>([]);
const scanned = ref(false);
const scanning = ref(false);
const applying = ref(false);
const selected = ref<LocalHarnessPlan | null>(null);
const error = ref("");
const manualOpen = ref(false);
const preparing = ref(false);
const client = ref("codex");
const manualConfig = ref("");
const clients = [
  { value: "codex", label: "Codex" },
  { value: "claude_code", label: "Claude Code" },
  { value: "cursor", label: "Cursor" },
  { value: "claude_desktop", label: "Claude Desktop" },
  { value: "gemini_cli", label: "Gemini CLI" },
  { value: "antigravity", label: "Antigravity" },
  { value: "opencode", label: "OpenCode" },
];
const configPaths = computed<Record<string, string>>(() => ({
  codex: "~/.codex/config.toml",
  claude_code: "~/.claude.json",
  cursor: "~/.cursor/mcp.json",
  claude_desktop: "Claude Desktop local MCP config file",
  gemini_cli: "~/.gemini/settings.json",
  antigravity: "~/.gemini/antigravity/mcp_config.json",
  opencode: "~/.config/opencode/opencode.json",
}));
function changeClient(value: string) {
  client.value = value;
  manualConfig.value = "";
}
async function generateManualConfig() {
  if (!props.running || preparing.value) return;
  preparing.value = true;
  error.value = "";
  manualConfig.value = "";
  const target = client.value;
  const endpoint = props.endpoint;
  try {
    const bridge = await prepareGeminiLocalBridge();
    if (target !== client.value || endpoint !== props.endpoint) return;
    const command = bridge.binaryPath;
    const args = ["mcp-stdio", endpoint];
    if (target === "codex") {
      manualConfig.value = `[mcp_servers.coding-tools]\ncommand = ${JSON.stringify(command)}\nargs = ${JSON.stringify(args)}`;
    } else if (target === "opencode") {
      manualConfig.value = JSON.stringify({ mcp: { "coding-tools": { type: "local", command: [command, ...args], enabled: true } } }, null, 2);
    } else {
      manualConfig.value = JSON.stringify({ mcpServers: { "coding-tools": { ...(target === "claude_code" ? { type: "stdio" } : {}), command, args } } }, null, 2);
    }
  } catch (e) { error.value = String(e); } finally { preparing.value = false; }
}
async function copyManualConfig() {
  try {
    await navigator.clipboard.writeText(manualConfig.value);
    showToast("Client config snippet copied", { kind: "success" });
  } catch (e) { error.value = String(e); }
}

async function scan() {
  if (scanning.value || applying.value) return;
  scanning.value = true;
  selected.value = null;
  error.value = "";
  try {
    plans.value = await detectLocalHarnesses();
    scanned.value = true;
  } catch (e) {
    error.value = String(e);
  } finally { scanning.value = false; }
}

async function apply() {
  const plan = selected.value;
  if (!plan || applying.value || plan.warning || plan.alreadyConfigured) return;
  applying.value = true;
  error.value = "";
  try {
    await configureLocalHarness(plan.sourceClient, plan.revision);
    selected.value = null;
    showToast("MCP configuration added. Restart your AI client and verify the connection.", { kind: "success" });
  } catch (e) {
    error.value = String(e);
    return;
  } finally { applying.value = false; }
  await scan();
}
</script>

<template>
  <GlassCard>
    <div class="ui-section-heading">
      <div>
        <h2>Auto-Configure Local AI Clients</h2>
        <p>Detects existing client config files, previews changes, and adds only Coding Tools MCP without removing other servers.</p>
      </div>
      <BaseButton size="sm" :busy="scanning" :disabled="applying" @click="scan">{{ scanned ? 'Re-detect' : 'Detect Local Clients' }}</BaseButton>
    </div>
    <p v-if="error" role="alert" class="ui-banner ui-banner--warning mt-3">{{ error }}</p>
    <p v-if="scanned && !plans.length" class="mt-3 text-xs text-[var(--ui-text-muted)]">No supported client config files found. Open the target client once or use manual setup.</p>
    <div v-for="plan in plans" :key="plan.sourceClient" class="ui-inset mt-2 p-3">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="min-w-0">
          <strong class="text-sm">{{ plan.sourceLabel }}</strong>
          <p class="break-all text-xs text-[var(--ui-text-muted)]">{{ plan.displayPath }}</p>
          <p v-if="plan.warning" class="mt-1 text-xs text-[var(--ui-warning)]">{{ plan.warning }}</p>
        </div>
        <span v-if="plan.alreadyConfigured" class="text-xs text-[var(--ui-success)]">Already configured (connection unverified)</span>
        <BaseButton v-else size="sm" variant="secondary" :disabled="!!plan.warning || applying || !running" @click="selected = plan">{{ 'Preview & Configure' }}</BaseButton>
      </div>
      <div v-if="selected?.sourceClient === plan.sourceClient" class="mt-3 space-y-2 border-t border-[var(--ui-line)] pt-3">
        <p class="text-xs text-[var(--ui-text-secondary)]">Adds only the entry below and backs up the original file automatically. Existing MCPs and auth settings remain unchanged.</p>
        <pre class="overflow-auto whitespace-pre-wrap break-all text-xs">{{ plan.entryPreview }}</pre>
        <div class="flex flex-wrap gap-2">
          <BaseButton size="sm" :busy="applying" :disabled="!running" @click="apply">{{ 'Confirm Add & Back Up' }}</BaseButton>
          <BaseButton size="sm" variant="ghost" :disabled="applying" @click="selected = null">Cancel</BaseButton>
        </div>
      </div>
    </div>
    <p v-if="!running" class="mt-2 text-xs text-[var(--ui-text-muted)]">You can detect clients now; start the MCP service before writing config.</p>
    <BaseButton class="mt-3" size="sm" variant="secondary" :aria-expanded="manualOpen" @click="manualOpen = !manualOpen">{{ manualOpen ? 'Hide Manual Setup' : 'Manual Setup for Other Clients' }}</BaseButton>
    <div v-if="manualOpen" class="ui-inset mt-3 space-y-3 p-3">
      <SelectField :model-value="client" :options="clients" label="Select Client" :disabled="preparing" @update:model-value="changeClient" />
      <p class="text-xs text-[var(--ui-text-secondary)]">{{ `Generates a local native bridge config without public URLs or copying extra tokens. Merge into ${configPaths[client]} without overwriting existing settings, then restart the client.` }}</p>
      <BaseButton size="sm" :busy="preparing" :disabled="!running" @click="generateManualConfig">Generate Config</BaseButton>
      <template v-if="manualConfig">
        <pre class="overflow-auto whitespace-pre-wrap break-all text-xs">{{ manualConfig }}</pre>
        <BaseButton size="sm" variant="secondary" @click="copyManualConfig">Copy Config Snippet</BaseButton>
      </template>
    </div>
    <BaseButton class="mt-3" size="sm" variant="ghost" @click="emit('open-backups')">{{ 'Manage Config Backups & Restore' }}</BaseButton>
  </GlassCard>
</template>
