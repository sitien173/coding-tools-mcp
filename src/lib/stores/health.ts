import { computed, ref } from "vue";
import type { HealthItem } from "$lib/api/health";
import { isActionableHealthFailure } from "$lib/ui-model";

const globalHealthItems = ref<HealthItem[]>([]);
const globalHealthError = ref<string | null>(null);

export const globalHealthSummary = computed(() => {
  const failed = globalHealthItems.value.filter(isActionableHealthFailure);
  const total = globalHealthItems.value.length;
  if (globalHealthError.value) {
    return {
      state: "error" as const,
      label: "Check Failed",
      detail: globalHealthError.value,
      failed,
      total,
    };
  }
  if (failed.length > 0) {
    return {
      state: "warning" as const,
      label: "Attention Needed",
      detail: `${failed.length} / ${total} health checks failed`,
      failed,
      total,
    };
  }
  if (total > 0) {
    return {
      state: "healthy" as const,
      label: "Connected",
      detail: `All ${total} health checks passed`,
      failed,
      total,
    };
  }
  return {
    state: "unknown" as const,
    label: "Pending Check",
    detail: "System health has not been checked yet",
    failed,
    total,
  };
});

/** Reuse the connection page's diagnostic result instead of checking twice. */
export function recordConnectionHealth(items: HealthItem[], error: string | null = null) {
  globalHealthItems.value = items;
  globalHealthError.value = error;
}
