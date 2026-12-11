import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { useRoute } from "vue-router";
import {
  approveComputerScreenRequest,
  decideComputerSensitiveAction,
  enableComputerAccess,
  getComputerScreenStatus,
  listComputerAvailableApps,
  pauseComputerAccess,
  requestComputerAccessibilityPermission,
  requestComputerScreenPermission,
  resumeComputerAccess,
  revokeComputerScreenAccess,
  type ComputerApplication,
  type ComputerScreenStatus,
} from "$lib/api/computer";
import { listToolAuditRecords, type ToolAuditRecord } from "$lib/api/tool-audit";
import { formatFullDateTime } from "$lib/formatters";
import { showToast } from "$lib/stores/toast";
import { t } from "../i18n";

const COMPUTER_POLL_INTERVAL_MS = 3_000;
const COMPUTER_AUDIT_LIMIT = 30;

export const MANUAL_DURATION_OPTIONS = [
  { value: "5", get label() { return t("computer.manual.duration5m"); } },
  { value: "15", get label() { return t("computer.manual.duration15m"); } },
  { value: "60", get label() { return t("computer.manual.duration1h"); } },
  { value: "480", get label() { return t("computer.manual.duration8h"); } },
  { value: "1440", get label() { return t("computer.manual.duration24h"); } },
  { value: "0", get label() { return t("computer.manual.durationPermanent"); } },
];

export const MANUAL_SCOPE_OPTIONS = [
  { value: "observe", get label() { return t("computer.view.scopeObserve"); } },
  { value: "control", get label() { return t("computer.view.scopeControl"); } },
];

function describeScreenPermissionDiagnostic(status: ComputerScreenStatus | null): string {
  const diagnostic = status?.screenPermissionDiagnostic;
  if (!diagnostic?.ok) return t("computer.diag.troubleshootUnavailable");
  if (!diagnostic.is_app_bundle) {
    return t("computer.diag.troubleshootNotAppBundle");
  }
  if (diagnostic.bundle_id !== diagnostic.expected_bundle_id) {
    return t("computer.diag.troubleshootBundleMismatch");
  }
  if (diagnostic.signature_type === "ad_hoc") {
    return t("computer.diag.troubleshootAdHoc");
  }
  if (diagnostic.signature_type === "unsigned_or_unknown") {
    return t("computer.diag.troubleshootUnsigned");
  }
  if (diagnostic.capture_usage_description_present === false) {
    return t("computer.diag.troubleshootMissingUsage");
  }
  return t("computer.diag.troubleshootSignedPreflight");
}

export function useComputerSettings() {
  const route = useRoute();
  const isControlPanel = computed(() => route.query.panel !== "audit");

  const computer = ref<ComputerScreenStatus | null>(null);
  const computerBusy = ref(false);
  const computerApps = ref<ComputerApplication[]>([]);
  const selectedComputerApp = ref("");
  const manualScope = ref<"observe" | "control">("observe");
  const manualDuration = ref("15");
  const manualTargetApp = ref("");
  const confirmPermanent = ref(false);
  const computerAuditRecords = ref<ToolAuditRecord[]>([]);
  const computerAuditHealth = ref("");
  const auditBusy = ref(false);

  const computerAppOptions = computed(() =>
    computerApps.value.map((app) => ({ value: app.bundle_id, label: app.name })),
  );

  const manualExpiryLabel = computed(() => {
    if (!computer.value?.manualEnabled) return t("computer.view.notEnabled");
    if (computer.value.manualExpiresAtMs === null) return t("computer.manual.permanentExpiry");
    return t("computer.manual.expiresAt", { time: formatFullDateTime(computer.value.manualExpiresAtMs) });
  });

  const screenPermissionTroubleshooting = computed(() =>
    describeScreenPermissionDiagnostic(computer.value),
  );

  async function refreshComputerAudit() {
    if (auditBusy.value) return;
    auditBusy.value = true;
    try {
      const page = await listToolAuditRecords({ search: "computer_", limit: COMPUTER_AUDIT_LIMIT });
      computerAuditRecords.value = page.records.filter((record) =>
        record.toolName.startsWith("computer_"),
      );
      computerAuditHealth.value = page.healthMessage ?? "";
    } catch (error) {
      computerAuditHealth.value = String(error);
    } finally {
      auditBusy.value = false;
    }
  }

  async function refreshComputerApps() {
    try {
      const apps = await listComputerAvailableApps();
      computerApps.value = apps.applications ?? [];
      if (!computerApps.value.some((app) => app.bundle_id === manualTargetApp.value)) {
        manualTargetApp.value = "";
      }
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.loadAppsFailed"), kind: "error" });
    }
  }

  async function enableManualComputer() {
    if (computerBusy.value) return;
    const duration = Number(manualDuration.value);
    if (duration === 0 && !confirmPermanent.value) {
      showToast(t("computer.toast.confirmPermanent"), { title: t("computer.toast.confirmPermanentTitle"), kind: "error" });
      return;
    }
    if (manualScope.value === "control" && !manualTargetApp.value) {
      showToast(t("computer.toast.selectTargetApp"), { kind: "error" });
      return;
    }
    computerBusy.value = true;
    try {
      computer.value = await enableComputerAccess(
        manualScope.value,
        duration,
        manualScope.value === "control" ? manualTargetApp.value : undefined,
      );
      confirmPermanent.value = false;
      showToast(t("computer.toast.manualEnabled"), { kind: "success", duration: 6500 });
      void refreshComputerAudit();
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.enableFailed"), kind: "error" });
    } finally {
      computerBusy.value = false;
    }
  }

  async function decideSensitiveAction(approve: boolean) {
    const confirmationId = computer.value?.pendingSensitiveActionId;
    if (!confirmationId || computerBusy.value) return;
    computerBusy.value = true;
    try {
      computer.value = await decideComputerSensitiveAction(confirmationId, approve);
      showToast(
        approve ? t("computer.toast.sensitiveApproved") : t("computer.toast.sensitiveDenied"),
        { kind: "info" },
      );
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.sensitiveFailed"), kind: "error" });
    } finally {
      computerBusy.value = false;
    }
  }

  async function toggleComputerPause() {
    if (computerBusy.value || !computer.value?.active) return;
    computerBusy.value = true;
    try {
      computer.value = computer.value.paused
        ? await resumeComputerAccess()
        : await pauseComputerAccess();
      showToast(
        computer.value.paused ? t("computer.toast.paused") : t("computer.toast.resumed"),
        { kind: "info" },
      );
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.togglePauseFailed"), kind: "error" });
    } finally {
      computerBusy.value = false;
    }
  }

  async function requestAccessibilityPermission() {
    try {
      computer.value = await requestComputerAccessibilityPermission();
      if (!computer.value.accessibilityGranted) {
        showToast(t("computer.toast.accessibilityHint"), {
          kind: "info",
          duration: 7000,
        });
      }
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.accessibilityFailed"), kind: "error" });
    }
  }

  async function requestScreenPermission() {
    try {
      computer.value = await requestComputerScreenPermission();
      if (!computer.value.screenRecordingGranted) {
        showToast(t("computer.toast.screenHint"), { kind: "info", duration: 7000 });
      }
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.screenFailed"), kind: "error" });
    }
  }

  let screenInFlight = false;
  let disposed = false;

  async function refreshComputerScreen() {
    if (screenInFlight || disposed) return;
    screenInFlight = true;
    try {
      const previous = computer.value?.pendingRequestId;
      const next = await getComputerScreenStatus();
      if (disposed) return;
      computer.value = next;
      if (next.supported === false) {
        stopPoll();
      }
      if (
        next.pendingScope === "control" &&
        next.pendingRequestId &&
        next.pendingRequestId !== previous
      ) {
        const result = await listComputerAvailableApps();
        if (disposed) return;
        computerApps.value = result.applications || [];
        selectedComputerApp.value = "";
      }
    } catch (error) {
      console.warn("[useComputerSettings] failed to refresh screen status:", error);
    } finally {
      screenInFlight = false;
    }
  }

  async function approveComputer() {
    const requestId = computer.value?.pendingRequestId;
    if (!requestId || computerBusy.value) return;
    computerBusy.value = true;
    try {
      const control = computer.value?.pendingScope === "control";
      const preflightFailed = computer.value?.screenRecordingGranted === false;
      computer.value = await approveComputerScreenRequest(
        requestId,
        control ? selectedComputerApp.value : undefined,
      );
      showToast(
        preflightFailed
          ? t("computer.toast.approvePreflightFailed")
          : control
            ? t("computer.toast.approveControl")
            : t("computer.toast.approveObserve"),
        { kind: preflightFailed ? "info" : "success", duration: preflightFailed ? 8500 : 4000 },
      );
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.approveFailed"), kind: "error" });
    } finally {
      computerBusy.value = false;
    }
  }

  async function revokeComputer() {
    if (computerBusy.value) return;
    computerBusy.value = true;
    try {
      computer.value = await revokeComputerScreenAccess();
      showToast(t("computer.toast.revoked"), { kind: "info" });
    } catch (error) {
      showToast(String(error), { title: t("computer.toast.revokeFailed"), kind: "error" });
    } finally {
      computerBusy.value = false;
    }
  }

  watch(manualScope, (scope) => {
    // Listing all running applications is only needed for control grants.
    if (scope === "control" && !computerApps.value.length) void refreshComputerApps();
  });

  let computerPoll: ReturnType<typeof setInterval> | undefined;

  function stopPoll() {
    if (computerPoll !== undefined) {
      clearInterval(computerPoll);
      computerPoll = undefined;
    }
  }

  function startPollIfNeeded() {
    stopPoll();
    if (disposed || !isControlPanel.value || computer.value?.supported === false) return;
    // Approvals need timely updates while the control panel is visible on supported hosts.
    computerPoll = setInterval(() => {
      if (document.visibilityState === "visible" && isControlPanel.value && computer.value?.supported !== false) {
        void refreshComputerScreen();
      }
    }, COMPUTER_POLL_INTERVAL_MS);
  }

  watch(isControlPanel, (inControl) => {
    if (inControl) {
      void refreshComputerScreen().then(startPollIfNeeded);
    } else {
      stopPoll();
      void refreshComputerAudit();
    }
  });

  onMounted(() => {
    if (isControlPanel.value) {
      void refreshComputerScreen().then(startPollIfNeeded);
    } else {
      void refreshComputerAudit();
    }
  });

  onUnmounted(() => {
    disposed = true;
    stopPoll();
  });

  return {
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
  };
}
