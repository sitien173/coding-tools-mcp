<script setup lang="ts">
import { computed } from "vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SaveBar from "$src/components/ui/SaveBar.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import TextField from "$src/components/ui/TextField.vue";
import type { ProxyConfigDto } from "$lib/api/settings";
import { t } from "$lib/i18n";

const PROXY_MODE_OPTIONS = computed(() => [
  { value: "none", label: t("settings.proxy.modeNone") },
  { value: "system", label: t("settings.proxy.modeSystem") },
  { value: "manual", label: t("settings.proxy.modeManual") },
]);

defineProps<{
  proxy: ProxyConfigDto;
  dirty: boolean;
  saving: boolean;
  error: string;
}>();

const emit = defineEmits<{
  "update-proxy": [patch: Partial<ProxyConfigDto>];
  save: [];
}>();
</script>

<template>
  <GlassCard>
    <div class="ui-section-heading">
      <div>
        <h2>{{ t("settings.proxy.title") }}</h2>
        <p>{{ t("settings.proxy.desc") }}</p>
      </div>
    </div>
    <div class="ui-two-col">
      <SelectField
        :model-value="proxy.mode"
        :label="t('settings.proxy.modeLabel')"
        :options="PROXY_MODE_OPTIONS"
        @update:model-value="emit('update-proxy', { mode: $event })"
      />
      <TextField
        :model-value="proxy.url"
        :label="t('settings.proxy.urlLabel')"
        :disabled="proxy.mode !== 'manual'"
        placeholder="http://127.0.0.1:7890"
        :error="error"
        @update:model-value="emit('update-proxy', { url: $event })"
      />
    </div>
    <SaveBar :dirty="dirty" :busy="saving" :error="error" @save="emit('save')" />
  </GlassCard>
</template>
