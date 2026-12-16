<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import KeyValueSecretEditor from "$src/components/settings/KeyValueSecretEditor.vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import ModalDialog from "$src/components/ui/ModalDialog.vue";
import SegmentedControl from "$src/components/ui/SegmentedControl.vue";
import TextAreaField from "$src/components/ui/TextAreaField.vue";
import TextField from "$src/components/ui/TextField.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import {
  createEmptyUpstreamDraft,
  type UpstreamServerDraft,
} from "$lib/upstream-mcp/use-upstream-mcp";
import type { UpstreamExposeMode } from "$lib/api/upstream-mcp";

const props = defineProps<{
  open: boolean;
  initialDraft: UpstreamServerDraft;
  saving: boolean;
  error: string;
}>();

const emit = defineEmits<{
  close: [];
  submit: [draft: UpstreamServerDraft];
}>();

const form = reactive<UpstreamServerDraft>(createEmptyUpstreamDraft());
const advanced = ref(false);

const TRANSPORT_ITEMS = computed(() => [
  { value: "stdio", label: "Stdio Local Process" },
  { value: "streamable_http", label: "Streamable HTTP" },
  { value: "sse", label: "Legacy SSE" },
]);

const EXPOSE_ITEMS = computed(() => [
  { value: "direct", label: "Direct ({alias}__*)" },
  { value: "proxy", label: "Lazy Proxy (on-demand search)" },
]);

watch(
  () => [props.open, props.initialDraft] as const,
  ([open, source]) => {
    if (!open) return;
    advanced.value = false;
    Object.assign(form, {
      ...source,
      envRows: source.envRows.map((r) => ({ ...r })),
      headerRows: source.headerRows.map((r) => ({ ...r })),
      disabledTools: [...source.disabledTools],
      pinnedDirectTools: [...source.pinnedDirectTools],
      originalSecretEnvKeys: [...source.originalSecretEnvKeys],
      originalSecretHeaderKeys: [...source.originalSecretHeaderKeys],
    });
  },
  { immediate: true },
);

function handleSubmit() {
  emit("submit", {
    ...form,
    envRows: form.envRows.map((r) => ({ ...r })),
    headerRows: form.headerRows.map((r) => ({ ...r })),
    disabledTools: [...form.disabledTools],
    pinnedDirectTools: [...form.pinnedDirectTools],
    originalSecretEnvKeys: [...form.originalSecretEnvKeys],
    originalSecretHeaderKeys: [...form.originalSecretHeaderKeys],
  });
}
</script>

<template>
  <ModalDialog
    :open="open"
    :title="form.id ? 'Edit Upstream MCP Server' : 'Add Upstream MCP Server'"
    description="Mount local Stdio subprocesses or remote Streamable HTTP / Legacy SSE servers; sensitive credentials are stored isolated in the app secret store."
    :dismissible="!saving"
    @close="emit('close')"
  >
    <form class="max-h-[70vh] space-y-4 overflow-y-auto pr-1" @submit.prevent="handleSubmit">
      <div
        v-if="error"
        role="alert"
        class="rounded-[var(--ui-radius-control)] border border-[var(--ui-danger)]/30 bg-[var(--ui-danger-soft)] px-3 py-2 text-xs text-[var(--ui-danger)]"
      >
        {{ error }}
      </div>

      <div class="grid gap-3 sm:grid-cols-2">
        <TextField
          v-model="form.alias"
          label="Prefix Alias"
          placeholder="e.g. github / postgres / playwright"
          hint="Lowercase letters, digits, _ or - only (≤24 chars), used as prefix for direct tool names"
          :disabled="saving"
        />
        <TextField
          v-model="form.name"
          label="Display Name"
          placeholder="e.g. GitHub MCP"
          hint="Shown in the UI and tool descriptions"
          :disabled="saving"
        />
      </div>

      <TextField
        v-model="form.description"
        label="Purpose Description (Optional)"
        placeholder="Helps AI decide when to invoke this server in Lazy Proxy mode"
        :disabled="saving"
      />

      <BaseButton variant="ghost" size="sm" :aria-expanded="advanced" @click="advanced = !advanced">{{ advanced ? 'Hide Advanced Options' : 'Advanced Options (Tool mode, Working dir, Timeouts)' }}</BaseButton>
      <div v-if="advanced" class="space-y-1.5">
        <span class="block text-xs font-medium text-[var(--ui-text-secondary)]">Exposure Mode</span>
        <SegmentedControl
          :items="EXPOSE_ITEMS"
          :model-value="form.exposeMode"
          :disabled="saving"
          aria-label="Select tool exposure mode"
          @update:model-value="form.exposeMode = $event as UpstreamExposeMode"
        />
      </div>

      <div class="space-y-1.5">
        <span class="block text-xs font-medium text-[var(--ui-text-secondary)]">Transport Protocol</span>
        <SegmentedControl
          :items="TRANSPORT_ITEMS"
          :model-value="form.transportType"
          :disabled="saving"
          aria-label="Select upstream transport protocol"
          @update:model-value="form.transportType = $event as 'stdio' | 'streamable_http' | 'sse'"
        />
      </div>

      <!-- Stdio Fields -->
      <template v-if="form.transportType === 'stdio'">
        <TextField
          v-model="form.command"
          label="Launch Command"
          placeholder="e.g. npx / uvx / /usr/local/bin/my-mcp"
          hint="Inherits Global Executable PATH automatically; no need to write full Homebrew paths"
          :disabled="saving"
        />
        <TextAreaField
          v-model="form.argsText"
          label="Command Arguments (one per line)"
          placeholder="-y&#10;@modelcontextprotocol/server-github"
          :rows="3"
          :disabled="saving"
        />
        <TextField
          v-if="advanced"
          v-model="form.cwd"
          label="Working Directory (Optional)"
          placeholder="Leave blank for default directory"
          :disabled="saving"
        />

        <KeyValueSecretEditor
          title="Environment Variables (Env)"
          add-label="Add Variable"
          empty-hint="No environment variables yet. Toggle the lock icon to store tokens / API keys encrypted in SecretStore."
          key-placeholder="KEY"
          value-placeholder="VALUE"
          delete-aria-label="Delete variable"
          secret-title-on="Marked as encrypted credential (stored in SecretStore)"
          secret-title-off="Click to mark as encrypted credential"
          :rows="form.envRows"
          :disabled="saving"
        />
      </template>

      <!-- HTTP / SSE Fields -->
      <template v-else>
        <TextField
          v-model="form.url"
          :label="form.transportType === 'sse' ? 'Legacy SSE Endpoint URL' : 'Streamable HTTP Endpoint URL'"
          :placeholder="form.transportType === 'sse' ? 'https://example.com/sse' : 'https://example.com/mcp'"
          :disabled="saving"
        />

        <div class="space-y-1.5">
          <TextField
            v-model="form.bearerTokenInput"
            type="password"
            label="Bearer Token (Optional, stored in SecretStore)"
            :placeholder="form.hasStoredBearer && !form.clearBearerToken ? 'Encrypted & saved (leave blank to keep current)' : 'Enter access token'"
            :disabled="saving"
          />
          <div v-if="form.hasStoredBearer" class="flex items-center justify-between text-xs text-[var(--ui-text-muted)]">
            <span>{{ form.clearBearerToken ? 'Stored Bearer Token will be cleared on save' : 'Bearer Token is securely stored' }}</span>
            <button
              type="button"
              class="text-[var(--ui-danger)] hover:underline"
              @click="form.clearBearerToken = !form.clearBearerToken"
            >
              {{ form.clearBearerToken ? 'Undo clear' : 'Clear existing token' }}
            </button>
          </div>
        </div>

        <ToggleSwitch
          v-if="advanced"
          v-model="form.useProxy"
          label="Use global network proxy"
          description='Follows "Software & Tools → Network Proxy" when accessing restricted remote MCPs'
          :disabled="saving"
        />

        <KeyValueSecretEditor
          title="Custom HTTP Headers"
          add-label="Add Header"
          empty-hint="Add headers such as X-API-Key; toggle the lock icon to store encrypted."
          key-placeholder="Header-Name"
          value-placeholder="Value"
          delete-aria-label="Delete Header"
          :rows="form.headerRows"
          :disabled="saving"
        />
      </template>

      <div v-if="advanced" class="grid gap-3 sm:grid-cols-2">
        <TextField
          v-model="form.callTimeoutSecs"
          type="number"
          label="Call Timeout (sec)"
          hint="Single tools/call timeout (5–600, default 60)"
          :disabled="saving"
        />
        <TextField
          v-if="form.transportType === 'stdio'"
          v-model="form.idleTimeoutSecs"
          type="number"
          label="Idle Reclamation (sec)"
          hint="Stop subprocess after idle period (0 = keep alive, default 900)"
          :disabled="saving"
        />
      </div>

      <div class="flex items-center justify-end gap-2 border-t border-[var(--ui-line)] pt-4">
        <BaseButton variant="secondary" :disabled="saving" @click="emit('close')">Cancel</BaseButton>
        <BaseButton type="submit" variant="primary" :busy="saving">
          {{ form.id ? 'Save Changes' : 'Add Server' }}
        </BaseButton>
      </div>
    </form>
  </ModalDialog>
</template>
