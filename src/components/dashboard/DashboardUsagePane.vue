<script setup lang="ts">
import { computed } from "vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import type { ServiceUsageStats } from "$lib/api/usage";
import type { UsageChart, UsagePoint, UsageTotals } from "$lib/dashboard";
import type { DashboardWorkspaceRow } from "$lib/dashboard-types";
import { formatCompactNumber } from "$lib/formatters";
import { t } from "$lib/i18n";

const props = defineProps<{
  auxiliaryError: string;
  totals: UsageTotals;
  samples: UsagePoint[];
  chart: UsageChart;
  ordered: DashboardWorkspaceRow[];
  usage: Record<string, ServiceUsageStats[]>;
}>();

const tokensByWorkspace = computed(() => {
  const result = new Map<string, number>();
  for (const [id, stats] of Object.entries(props.usage)) {
    let sum = 0;
    for (const item of stats) sum += item.estimatedTokens;
    result.set(id, sum);
  }
  return result;
});
</script>

<template>
  <GlassCard>
    <div class="ui-section-heading">
      <div>
        <h2>{{ t("dashboard.usage.title") }}</h2>
        <p>{{ t("dashboard.usage.description") }}</p>
      </div>
      <span class="rounded-full bg-[var(--ui-accent-soft)] px-3 py-1 text-xs font-medium text-[var(--ui-accent)]">
        {{ t("dashboard.usage.samplingBadge") }}
      </span>
    </div>

    <div class="space-y-4">
      <p v-if="auxiliaryError" class="ui-danger text-xs" role="alert">{{ t("dashboard.usage.errorBanner", { error: auxiliaryError }) }}</p>
      <div class="ui-metric-grid">
        <div>
          <span>{{ t("dashboard.usage.estimatedTokens") }}</span>
          <strong>{{ formatCompactNumber(totals.estimatedTokens) }}</strong>
        </div>
        <div>
          <span>{{ t("dashboard.usage.toolCalls") }}</span>
          <strong>{{ formatCompactNumber(totals.toolCallCount) }}</strong>
        </div>
        <div>
          <span>{{ t("dashboard.usage.totalRequests") }}</span>
          <strong>{{ formatCompactNumber(totals.requestCount) }}</strong>
        </div>
        <div>
          <span>{{ t("dashboard.usage.errorResponses") }}</span>
          <strong>{{ formatCompactNumber(totals.errorCount) }}</strong>
        </div>
      </div>

      <div class="ui-inset p-4">
        <div class="flex items-center justify-between gap-2">
          <h3 class="text-sm font-semibold">{{ t("dashboard.usage.trendTitle") }}</h3>
          <span class="ui-muted">{{ t("dashboard.usage.trendInterval") }}</span>
        </div>
        <svg
          v-if="samples.length > 1"
          viewBox="0 0 100 40"
          preserveAspectRatio="none"
          class="ui-usage-chart"
          role="img"
          :aria-label="t('dashboard.usage.chartAria')"
        >
          <path :d="chart.path" fill="none" stroke="var(--ui-accent)" stroke-width="1.5" vector-effect="non-scaling-stroke" />
        </svg>
        <p v-else class="py-6 text-center text-xs text-[var(--ui-text-muted)]">{{ t("dashboard.usage.chartWaiting") }}</p>
        <p class="ui-muted">
          {{
            t("dashboard.usage.breakdown", {
              input: formatCompactNumber(totals.estimatedInputTokens),
              output: formatCompactNumber(totals.estimatedOutputTokens),
              tool: formatCompactNumber(totals.estimatedToolCallTokens),
            })
          }}
        </p>
      </div>

      <div v-if="ordered.length" class="space-y-0.5">
        <p v-for="row in ordered" :key="row.workspace.id" class="ui-data-row text-xs">
          <span class="font-medium text-[var(--ui-text-secondary)]">{{ row.workspace.name }}</span>
          <strong class="font-mono">{{ formatCompactNumber(tokensByWorkspace.get(row.workspace.id) ?? 0) }}</strong>
        </p>
      </div>
    </div>
  </GlassCard>
</template>
