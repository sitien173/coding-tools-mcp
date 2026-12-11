<script setup lang="ts">
import BaseButton from "$src/components/ui/BaseButton.vue";
import type { ToolAuditRecord } from "$lib/api/tool-audit";
import { formatAuditAuthLabel, formatAuditErrorLabel } from "$lib/audit/use-tool-audit";
import { formatFullDateTime } from "$lib/formatters";
import { t } from "$lib/i18n";

defineProps<{
  records: ToolAuditRecord[];
  healthMessage: string;
  busy: boolean;
}>();

const emit = defineEmits<{
  refresh: [];
}>();
</script>

<template>
  <div class="mt-5 border-t border-[var(--ui-line)] pt-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <h3 class="text-sm font-semibold">{{ t("computer.audit.title") }}</h3>
        <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
          {{ t("computer.audit.desc") }}
        </p>
      </div>
      <BaseButton variant="ghost" :busy="busy" @click="emit('refresh')">{{ t("computer.audit.refresh") }}</BaseButton>
    </div>
    <p v-if="healthMessage" class="ui-danger mt-2 text-xs" role="alert">{{ healthMessage }}</p>
    <div class="mt-3 max-h-72 space-y-2 overflow-y-auto">
      <div
        v-for="(record, index) in records"
        :key="record.requestId || index"
        class="ui-inset grid gap-1 p-3 text-xs"
      >
        <div class="flex flex-wrap items-center justify-between gap-2">
          <strong>{{ record.toolName }}{{ record.actionName ? " / " + record.actionName : "" }}</strong>
          <span :class="record.outcome === 'success' ? 'text-[var(--ui-success)]' : 'text-[var(--ui-danger)]'">
            {{ record.outcome === "success" ? t("computer.audit.outcomeSuccess") : t("computer.audit.outcomeFailed") }}
          </span>
        </div>
        <p class="break-all text-[var(--ui-text-muted)]">
          {{ formatFullDateTime(record.timestampMs) }} · {{ formatAuditAuthLabel(record).text }} · {{
            t("computer.audit.clientPrefix", {
              client:
                record.clientId ||
                (record.authMethod === "shared_bearer"
                  ? t("computer.audit.sharedBearerClient")
                  : t("computer.audit.noClientId")),
            })
          }}
        </p>
        <p v-if="record.errorCategory" class="text-[var(--ui-text-muted)]">
          {{ t("computer.audit.errorCategory", { error: formatAuditErrorLabel(record.errorCategory) }) }}
        </p>
      </div>
      <p v-if="!records.length" class="text-xs text-[var(--ui-text-muted)]">
        {{ t("computer.audit.empty") }}
      </p>
    </div>
  </div>
</template>
