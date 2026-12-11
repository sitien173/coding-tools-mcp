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
import { t } from "$lib/i18n";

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
  { value: "stdio", label: t("upstream.editor.transportStdio") },
  { value: "streamable_http", label: "Streamable HTTP" },
  { value: "sse", label: "Legacy SSE" },
]);

const EXPOSE_ITEMS = computed(() => [
  { value: "direct", label: t("upstream.editor.exposeDirect") },
  { value: "proxy", label: t("upstream.editor.exposeProxy") },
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
    :title="form.id ? t('upstream.editor.titleEdit') : t('upstream.editor.titleAdd')"
    :description="t('upstream.editor.desc')"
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
          :label="t('upstream.editor.aliasLabel')"
          :placeholder="t('upstream.editor.aliasPlaceholder')"
          :hint="t('upstream.editor.aliasHint')"
          :disabled="saving"
        />
        <TextField
          v-model="form.name"
          :label="t('upstream.editor.nameLabel')"
          :placeholder="t('upstream.editor.namePlaceholder')"
          :hint="t('upstream.editor.nameHint')"
          :disabled="saving"
        />
      </div>

      <TextField
        v-model="form.description"
        :label="t('upstream.editor.descLabel')"
        :placeholder="t('upstream.editor.descPlaceholder')"
        :disabled="saving"
      />

      <BaseButton variant="ghost" size="sm" :aria-expanded="advanced" @click="advanced = !advanced">{{ advanced ? t("upstream.editor.hideAdvanced") : t("upstream.editor.showAdvanced") }}</BaseButton>
      <div v-if="advanced" class="space-y-1.5">
        <span class="block text-xs font-medium text-[var(--ui-text-secondary)]">{{ t("upstream.editor.exposeModeLabel") }}</span>
        <SegmentedControl
          :items="EXPOSE_ITEMS"
          :model-value="form.exposeMode"
          :disabled="saving"
          :aria-label="t('upstream.editor.exposeModeAria')"
          @update:model-value="form.exposeMode = $event as UpstreamExposeMode"
        />
      </div>

      <div class="space-y-1.5">
        <span class="block text-xs font-medium text-[var(--ui-text-secondary)]">{{ t("upstream.editor.transportLabel") }}</span>
        <SegmentedControl
          :items="TRANSPORT_ITEMS"
          :model-value="form.transportType"
          :disabled="saving"
          :aria-label="t('upstream.editor.transportAria')"
          @update:model-value="form.transportType = $event as 'stdio' | 'streamable_http' | 'sse'"
        />
      </div>

      <!-- Stdio Fields -->
      <template v-if="form.transportType === 'stdio'">
        <TextField
          v-model="form.command"
          :label="t('upstream.editor.commandLabel')"
          :placeholder="t('upstream.editor.commandPlaceholder')"
          :hint="t('upstream.editor.commandHint')"
          :disabled="saving"
        />
        <TextAreaField
          v-model="form.argsText"
          :label="t('upstream.editor.argsLabel')"
          placeholder="-y&#10;@modelcontextprotocol/server-github"
          :rows="3"
          :disabled="saving"
        />
        <TextField
          v-if="advanced"
          v-model="form.cwd"
          :label="t('upstream.editor.cwdLabel')"
          :placeholder="t('upstream.editor.cwdPlaceholder')"
          :disabled="saving"
        />

        <KeyValueSecretEditor
          :title="t('upstream.editor.envTitle')"
          :add-label="t('upstream.editor.envAdd')"
          :empty-hint="t('upstream.editor.envEmpty')"
          key-placeholder="KEY"
          value-placeholder="VALUE"
          :delete-aria-label="t('upstream.editor.envDeleteAria')"
          :secret-title-on="t('upstream.editor.secretOn')"
          :secret-title-off="t('upstream.editor.secretOff')"
          :rows="form.envRows"
          :disabled="saving"
        />
      </template>

      <!-- HTTP / SSE Fields -->
      <template v-else>
        <TextField
          v-model="form.url"
          :label="form.transportType === 'sse' ? t('upstream.editor.urlLabelSse') : t('upstream.editor.urlLabelHttp')"
          :placeholder="form.transportType === 'sse' ? 'https://example.com/sse' : 'https://example.com/mcp'"
          :disabled="saving"
        />

        <div class="space-y-1.5">
          <TextField
            v-model="form.bearerTokenInput"
            type="password"
            :label="t('upstream.editor.bearerLabel')"
            :placeholder="form.hasStoredBearer && !form.clearBearerToken ? t('upstream.editor.bearerStoredPlaceholder') : t('upstream.editor.bearerPlaceholder')"
            :disabled="saving"
          />
          <div v-if="form.hasStoredBearer" class="flex items-center justify-between text-xs text-[var(--ui-text-muted)]">
            <span>{{ form.clearBearerToken ? t("upstream.editor.bearerWillClear") : t("upstream.editor.bearerStoredStatus") }}</span>
            <button
              type="button"
              class="text-[var(--ui-danger)] hover:underline"
              @click="form.clearBearerToken = !form.clearBearerToken"
            >
              {{ form.clearBearerToken ? t("upstream.editor.bearerUndoClear") : t("upstream.editor.bearerClear") }}
            </button>
          </div>
        </div>

        <ToggleSwitch
          v-if="advanced"
          v-model="form.useProxy"
          :label="t('upstream.editor.useProxyLabel')"
          :description="t('upstream.editor.useProxyDesc')"
          :disabled="saving"
        />

        <KeyValueSecretEditor
          :title="t('upstream.editor.headersTitle')"
          :add-label="t('upstream.editor.headersAdd')"
          :empty-hint="t('upstream.editor.headersEmpty')"
          key-placeholder="Header-Name"
          value-placeholder="Value"
          :delete-aria-label="t('upstream.editor.headersDeleteAria')"
          :rows="form.headerRows"
          :disabled="saving"
        />
      </template>

      <div v-if="advanced" class="grid gap-3 sm:grid-cols-2">
        <TextField
          v-model="form.callTimeoutSecs"
          type="number"
          :label="t('upstream.editor.callTimeoutLabel')"
          :hint="t('upstream.editor.callTimeoutHint')"
          :disabled="saving"
        />
        <TextField
          v-if="form.transportType === 'stdio'"
          v-model="form.idleTimeoutSecs"
          type="number"
          :label="t('upstream.editor.idleTimeoutLabel')"
          :hint="t('upstream.editor.idleTimeoutHint')"
          :disabled="saving"
        />
      </div>

      <div class="flex items-center justify-end gap-2 border-t border-[var(--ui-line)] pt-4">
        <BaseButton variant="secondary" :disabled="saving" @click="emit('close')">{{ t("common.cancel") }}</BaseButton>
        <BaseButton type="submit" variant="primary" :busy="saving">
          {{ form.id ? t("upstream.editor.submitSave") : t("upstream.editor.submitAdd") }}
        </BaseButton>
      </div>
    </form>
  </ModalDialog>
</template>
