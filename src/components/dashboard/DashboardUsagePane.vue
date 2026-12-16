<script setup lang="ts">
import { computed } from "vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import type { ServiceUsageStats } from "$lib/api/usage";
import type { UsageChart, UsagePoint, UsageTotals } from "$lib/dashboard";
import type { DashboardWorkspaceRow } from "$lib/dashboard-types";
import { formatCompactNumber } from "$lib/formatters";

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
        <h2>MCP Transfer Usage</h2>
        <p>Samples estimated JSON transfer and tool calls every 30s only while viewing this page (not model billing).</p>
      </div>
      <span class="rounded-full bg-[var(--ui-accent-soft)] px-3 py-1 text-xs font-medium text-[var(--ui-accent)]">
        Live on-demand sampling
      </span>
    </div>

    <div class="space-y-4">
      <p v-if="auxiliaryError" class="ui-danger text-xs" role="alert">{{ `Failed to update usage: ${auxiliaryError}. Keeping previous data.` }}</p>
      <div class="ui-metric-grid">
        <div>
          <span>Est. Tokens</span>
          <strong>{{ formatCompactNumber(totals.estimatedTokens) }}</strong>
        </div>
        <div>
          <span>Tool Calls</span>
          <strong>{{ formatCompactNumber(totals.toolCallCount) }}</strong>
        </div>
        <div>
          <span>Total Requests</span>
          <strong>{{ formatCompactNumber(totals.requestCount) }}</strong>
        </div>
        <div>
          <span>Error Responses</span>
          <strong>{{ formatCompactNumber(totals.errorCount) }}</strong>
        </div>
      </div>

      <div class="ui-inset p-4">
        <div class="flex items-center justify-between gap-2">
          <h3 class="text-sm font-semibold">Transfer Sampling Trend</h3>
          <span class="ui-muted">Sampled every 30s while open</span>
        </div>
        <svg
          v-if="samples.length > 1"
          viewBox="0 0 100 40"
          preserveAspectRatio="none"
          class="ui-usage-chart"
          role="img"
          aria-label="Estimated token transfer delta trend"
        >
          <path :d="chart.path" fill="none" stroke="var(--ui-accent)" stroke-width="1.5" vector-effect="non-scaling-stroke" />
        </svg>
        <p v-else class="py-6 text-center text-xs text-[var(--ui-text-muted)]">Collecting trend samples; the chart will appear after the next sample…</p>
        <p class="ui-muted">
          {{
            `Input ${formatCompactNumber(totals.estimatedInputTokens)} · Output ${formatCompactNumber(totals.estimatedOutputTokens)} · Tool payload ${formatCompactNumber(totals.estimatedToolCallTokens)}`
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
