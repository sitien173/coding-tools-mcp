<script setup lang="ts">
import BaseButton from "$src/components/ui/BaseButton.vue";
import type { ComputerScreenStatus } from "$lib/api/computer";
import { t } from "$lib/i18n";

defineProps<{
  computer: ComputerScreenStatus | null;
  busy: boolean;
  troubleshooting: string;
}>();

const emit = defineEmits<{
  "request-accessibility": [];
  "request-screen": [];
  refresh: [];
}>();
</script>

<template>
  <div
    v-if="computer?.accessibilityGranted === false"
    class="ui-inset mt-3 flex flex-wrap items-center justify-between gap-3 p-3"
  >
    <p class="text-xs text-[var(--ui-text-muted)]">{{ t("computer.diag.accessibilityHint") }}</p>
    <BaseButton variant="secondary" :disabled="busy" @click="emit('request-accessibility')">
      {{ t("computer.diag.requestAccessibility") }}
    </BaseButton>
  </div>

  <div v-if="computer && !computer.supported" class="ui-banner ui-banner--warning mt-3 text-xs">
    {{ t("computer.diag.unsupported") }}
  </div>

  <div
    v-else-if="computer?.screenRecordingGranted === false"
    class="ui-inset mt-3 flex flex-wrap items-start justify-between gap-3 p-3"
  >
    <div class="min-w-0 flex-1">
      <p class="text-xs font-semibold">
        {{
          computer.screenCaptureSucceededInSession
            ? t("computer.diag.captureSucceededInSession")
            : t("computer.diag.preflightFailed")
        }}
      </p>
      <p
        v-if="computer.screenCaptureSucceededInSession"
        class="mt-1 text-xs leading-5 text-[var(--ui-text-muted)]"
      >
        {{ t("computer.diag.captureSucceededHint") }}
      </p>
      <p class="mt-1 text-xs leading-5 text-[var(--ui-text-muted)]">
        {{ t("computer.diag.preflightNonBlockingHint") }}
      </p>
      <p class="mt-1 text-xs leading-5 text-[var(--ui-text-muted)]">{{ troubleshooting }}</p>
      <details class="mt-2 text-xs text-[var(--ui-text-muted)]">
        <summary class="cursor-pointer">{{ t("computer.diag.detailsSummary") }}</summary>
        <div class="mt-2 grid gap-1 break-all">
          <p>{{ t("computer.diag.actualBundleId", { value: computer.screenPermissionDiagnostic?.bundle_id || t("computer.diag.unavailable") }) }}</p>
          <p>{{ t("computer.diag.expectedBundleId", { value: computer.screenPermissionDiagnostic?.expected_bundle_id || "com.codingtools.mcp.desktop" }) }}</p>
          <p>{{ t("computer.diag.launchForm", { value: computer.screenPermissionDiagnostic?.is_app_bundle ? t("computer.diag.launchAppBundle") : t("computer.diag.launchStandalone") }) }}</p>
          <p>{{ t("computer.diag.bundlePath", { value: computer.screenPermissionDiagnostic?.bundle_path || t("computer.diag.unavailable") }) }}</p>
          <p>{{ t("computer.diag.executablePath", { value: computer.screenPermissionDiagnostic?.executable_path || t("computer.diag.unavailable") }) }}</p>
          <p>
            {{
              t("computer.diag.codeSignature", {
                value:
                  computer.screenPermissionDiagnostic?.signature_type === "ad_hoc"
                    ? t("computer.diag.sigAdHoc")
                    : computer.screenPermissionDiagnostic?.signature_type === "certificate"
                      ? t("computer.diag.sigCertificate")
                      : computer.screenPermissionDiagnostic?.signature_type === "unsigned_or_unknown"
                        ? t("computer.diag.sigUnknown")
                        : t("computer.diag.sigUnavailable"),
              })
            }}
          </p>
          <p>{{ t("computer.diag.signingTeamId", { value: computer.screenPermissionDiagnostic?.signing_team_id || t("computer.diag.signingTeamUnset") }) }}</p>
          <p>{{ t("computer.diag.signingIdentifier", { value: computer.screenPermissionDiagnostic?.signing_identifier || t("computer.diag.unavailable") }) }}</p>
          <p>
            {{
              t("computer.diag.usageDescription", {
                value:
                  computer.screenPermissionDiagnostic?.capture_usage_description_present === true
                    ? t("computer.diag.usagePresent")
                    : computer.screenPermissionDiagnostic?.capture_usage_description_present === false
                      ? t("computer.diag.usageMissing")
                      : t("computer.diag.usageOldBuild"),
              })
            }}
          </p>
          <p>{{ t("computer.diag.preflightCheck", { value: computer.screenPermissionDiagnostic?.preflight_granted ? t("computer.diag.preflightPassed") : t("computer.diag.preflightNotPassed") }) }}</p>
        </div>
      </details>
    </div>
    <div class="flex flex-wrap gap-2">
      <BaseButton variant="secondary" :disabled="busy" @click="emit('refresh')">{{ t("computer.diag.recheck") }}</BaseButton>
      <BaseButton variant="secondary" :disabled="busy" @click="emit('request-screen')">{{ t("computer.diag.requestScreen") }}</BaseButton>
    </div>
  </div>
</template>
