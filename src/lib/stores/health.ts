import { computed, ref } from "vue";
import type { HealthItem } from "$lib/api/health";
import { isActionableHealthFailure } from "$lib/ui-model";
import { t } from "../i18n";

const globalHealthItems = ref<HealthItem[]>([]);
const globalHealthError = ref<string | null>(null);

export const globalHealthSummary = computed(() => {
  const failed = globalHealthItems.value.filter(isActionableHealthFailure);
  const total = globalHealthItems.value.length;
  if (globalHealthError.value) {
    return {
      state: "error" as const,
      label: t("health.state.checkFailed"),
      detail: globalHealthError.value,
      failed,
      total,
    };
  }
  if (failed.length > 0) {
    return {
      state: "warning" as const,
      label: t("health.state.needsAttention"),
      detail: t("health.detail.failedCount", { failed: failed.length, total }),
      failed,
      total,
    };
  }
  if (total > 0) {
    return {
      state: "healthy" as const,
      label: t("health.state.healthy"),
      detail: t("health.detail.allPassed", { total }),
      failed,
      total,
    };
  }
  return {
    state: "unknown" as const,
    label: t("health.state.pending"),
    detail: t("health.detail.notCheckedYet"),
    failed,
    total,
  };
});

/** Reuse the connection page's diagnostic result instead of checking twice. */
export function recordConnectionHealth(items: HealthItem[], error: string | null = null) {
  globalHealthItems.value = items;
  globalHealthError.value = error;
}
