<script setup lang="ts">
import ComputerAuditPanel from "$src/components/settings/ComputerAuditPanel.vue";
import ComputerDiagnosticsBanner from "$src/components/settings/ComputerDiagnosticsBanner.vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SelectField from "$src/components/ui/SelectField.vue";
import StatusPill from "$src/components/ui/StatusPill.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import {
  MANUAL_DURATION_OPTIONS,
  MANUAL_SCOPE_OPTIONS,
  useComputerSettings,
} from "$lib/computer/use-computer-settings";
import { t } from "$lib/i18n";

withDefaults(
  defineProps<{
    panel?: "control" | "audit";
  }>(),
  { panel: "control" },
);

const {
  computer,
  computerBusy,
  computerAppOptions,
  selectedComputerApp,
  manualScope,
  manualDuration,
  manualTargetApp,
  confirmPermanent,
  computerAuditRecords,
  computerAuditHealth,
  auditBusy,
  manualExpiryLabel,
  screenPermissionTroubleshooting,
  refreshComputerAudit,
  refreshComputerApps,
  enableManualComputer,
  decideSensitiveAction,
  toggleComputerPause,
  requestAccessibilityPermission,
  requestScreenPermission,
  refreshComputerScreen,
  approveComputer,
  revokeComputer,
} = useComputerSettings();
</script>

<template>
  <div id="settings-computer" class="ui-stack">
    <GlassCard v-if="panel === 'audit'">
      <ComputerAuditPanel
        :records="computerAuditRecords"
        :health-message="computerAuditHealth"
        :busy="auditBusy"
        @refresh="refreshComputerAudit"
      />
    </GlassCard>

    <GlassCard v-else>
      <div class="section-heading flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 class="text-base font-semibold">{{ t("computer.view.title") }}</h2>
          <p class="mt-1 text-xs leading-5 text-[var(--ui-text-muted)]">
            {{ t("computer.view.desc") }}
          </p>
        </div>
        <StatusPill
          :status="computer?.active && !computer?.paused ? 'running' : 'stopped'"
          :label="computer?.paused ? t('computer.view.statusPaused') : computer?.manualEnabled ? t('computer.view.statusManual') : computer?.active ? t('computer.view.statusLegacy') : t('computer.view.statusUnauthorized')"
        />
      </div>

      <div class="ui-inset mt-4 grid gap-3 p-4">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <strong class="text-sm">{{ t("computer.view.manualTitle") }}</strong>
            <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
              {{ manualExpiryLabel }} ·
              {{
                computer?.manualEnabled
                  ? computer.manualScope === "control"
                    ? t("computer.view.scopeControl")
                    : t("computer.view.scopeObserve")
                  : t("computer.view.notEnabled")
              }}
            </p>
          </div>
          <div v-if="computer?.manualEnabled" class="flex flex-wrap gap-2">
            <BaseButton variant="secondary" size="sm" :disabled="computerBusy" @click="toggleComputerPause">
              {{ computer.manualPaused ? t("computer.view.resume") : t("computer.view.emergencyPause") }}
            </BaseButton>
            <BaseButton variant="secondary" size="sm" :disabled="computerBusy" @click="revokeComputer">
              {{ t("computer.view.closeNow") }}
            </BaseButton>
          </div>
        </div>

        <div class="settings-two-col">
          <SelectField v-model="manualScope" :label="t('computer.view.scopeLabel')" :options="MANUAL_SCOPE_OPTIONS" />
          <SelectField v-model="manualDuration" :label="t('computer.view.durationLabel')" :options="MANUAL_DURATION_OPTIONS" />
        </div>

        <div v-if="manualScope === 'control'" class="settings-two-col">
          <SelectField v-model="manualTargetApp" :label="t('computer.view.targetAppLabel')" :options="computerAppOptions" />
          <div class="flex items-end">
            <BaseButton variant="ghost" size="sm" :disabled="computerBusy" @click="refreshComputerApps">
              {{ t("computer.view.refreshApps") }}
            </BaseButton>
          </div>
        </div>

        <p v-if="manualScope === 'control'" class="text-xs leading-5 text-[var(--ui-text-muted)]">
          {{ t("computer.view.controlHint") }}
        </p>

        <div v-if="manualDuration === '0'" class="ui-inset p-3">
          <ToggleSwitch
            v-model="confirmPermanent"
            :label="t('computer.view.confirmPermanent')"
            :description="t('computer.view.confirmPermanentDesc')"
          />
        </div>

        <div class="flex flex-wrap gap-2">
          <BaseButton
            :busy="computerBusy"
            :disabled="
              !computer?.supported ||
              computerBusy ||
              (manualScope === 'control' && (!manualTargetApp || !computer?.accessibilityGranted)) ||
              (manualDuration === '0' && !confirmPermanent)
            "
            @click="enableManualComputer"
          >
            {{ computer?.manualEnabled ? t("computer.view.updateManual") : t("computer.view.enableManual") }}
          </BaseButton>
          <BaseButton v-if="computer?.manualEnabled" variant="ghost" :disabled="computerBusy" @click="revokeComputer">
            {{ t("computer.view.revokeAll") }}
          </BaseButton>
        </div>
      </div>

      <div
        v-if="computer?.active && computer.pendingSensitiveActionId"
        class="ui-inset mt-3 flex flex-wrap items-center gap-3 p-3"
      >
        <div class="min-w-0 flex-1">
          <strong class="text-xs">{{ t("computer.view.sensitiveTitle") }}</strong>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
            {{ t("computer.view.sensitiveTarget", { app: computer.pendingSensitiveActionApp ?? "", desc: computer.pendingSensitiveActionDescription ?? "" }) }}
          </p>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
            {{
              computer.pendingSensitiveActionApproved
                ? t("computer.view.sensitiveApprovedOnce")
                : t("computer.view.sensitiveApprovalHint")
            }}
            · {{ t("computer.view.remainingSeconds", { n: computer.pendingSensitiveActionExpiresInSeconds ?? 0 }) }}
          </p>
        </div>
        <BaseButton
          v-if="!computer.pendingSensitiveActionApproved"
          :disabled="computerBusy || computer.paused"
          @click="decideSensitiveAction(true)"
        >
          {{ t("computer.view.allowOnce") }}
        </BaseButton>
        <BaseButton variant="secondary" :disabled="computerBusy" @click="decideSensitiveAction(false)">
          {{ t("computer.view.deny") }}
        </BaseButton>
      </div>

      <ComputerDiagnosticsBanner
        :computer="computer"
        :busy="computerBusy"
        :troubleshooting="screenPermissionTroubleshooting"
        @request-accessibility="requestAccessibilityPermission"
        @request-screen="requestScreenPermission"
        @refresh="refreshComputerScreen"
      />

      <div v-if="computer?.pendingRequestId" class="ui-inset mt-3 flex flex-wrap items-center gap-3 p-3">
        <div class="min-w-0 flex-1">
          <strong class="text-xs">
            {{ t("computer.view.pendingRequestTitle", { scope: computer.pendingScope === "control" ? t("computer.view.scopeControl") : t("computer.view.scopeObserve") }) }}
          </strong>
          <p class="mt-1 text-xs text-[var(--ui-text-muted)]">
            {{ t("computer.view.pendingRequestMeta", { id: computer.pendingRequestId, seconds: computer.pendingExpiresInSeconds ?? 0 }) }}
          </p>
          <SelectField
            v-if="computer.pendingScope === 'control'"
            v-model="selectedComputerApp"
            class="mt-2"
            :label="t('computer.view.pendingTargetAppLabel')"
            :options="computerAppOptions"
          />
        </div>
        <BaseButton
          :busy="computerBusy"
          :disabled="!computer.supported || (computer.pendingScope === 'control' && (!computer.accessibilityGranted || !selectedComputerApp))"
          @click="approveComputer"
        >
          {{ computer.screenRecordingGranted === false ? t("computer.view.approveAndCapture") : t("computer.view.approve5Min") }}
        </BaseButton>
        <BaseButton variant="secondary" :disabled="computerBusy" @click="revokeComputer">
          {{ t("computer.view.deny") }}
        </BaseButton>
      </div>

      <div v-else class="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-[var(--ui-line)] pt-3">
        <span class="text-xs text-[var(--ui-text-muted)]">
          {{
            computer?.active
              ? `${t("computer.view.sessionSummary", { scope: computer.activeScope === "control" ? t("computer.view.scopeWordControl") : t("computer.view.scopeWordObserve"), seconds: computer.expiresInSeconds ?? 0 })}${computer.targetAppBundle ? " · " + computer.targetAppBundle : ""}${computer.remainingControlActions !== null ? " · " + t("computer.view.remainingActions", { n: computer.remainingControlActions }) : ""}`
              : t("computer.view.noApprovedSession")
          }}
        </span>
        <div v-if="computer?.active" class="flex flex-wrap items-center gap-2">
          <BaseButton variant="secondary" size="sm" :disabled="computerBusy" @click="toggleComputerPause">
            {{ computer.paused ? t("computer.view.resume") : t("computer.view.emergencyPause") }}
          </BaseButton>
          <BaseButton variant="secondary" size="sm" :disabled="computerBusy" @click="revokeComputer">
            {{ t("computer.view.revokeNow") }}
          </BaseButton>
        </div>
        <BaseButton v-else variant="ghost" size="sm" :disabled="computerBusy" @click="refreshComputerScreen">
          {{ t("computer.view.refreshStatus") }}
        </BaseButton>
      </div>
    </GlassCard>
  </div>
</template>

<style scoped>
.section-heading { min-width: 0; }
.settings-two-col {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.75rem;
  min-width: 0;
}
@container app-main (max-width: 700px) {
  .settings-two-col { grid-template-columns: 1fr; }
}
</style>
