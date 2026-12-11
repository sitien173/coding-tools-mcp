<script setup lang="ts">
import { computed, ref } from "vue";
import { Activity, ClipboardList, LayoutDashboard, Menu, Minimize2, Monitor, PlugZap, Plus, Search, Settings, X } from "@lucide/vue";
import appIcon from "$src/assets/app-icon.png";
import ThemeToggle from "./ThemeToggle.vue";
import { APP_VERSION } from "$lib/app-meta";
import { t } from "$lib/i18n";
import { isMacPlatform, searchShortcutLabel } from "$lib/platform";
import { globalMcpRuntimeState, workspaces } from "$lib/stores/app";
import { globalHealthSummary } from "$lib/stores/health";

defineProps<{
  dashboardActive?: boolean;
  auditActive?: boolean;
  settingsActive?: boolean;
  connectionActive?: boolean;
  devicesActive?: boolean;
}>();

const workspaceFilter = defineModel<string>("workspaceFilter", { default: "" });

const emit = defineEmits<{
  openDashboard: [];
  openAudit: [];
  openSearch: [];
  addWorkspace: [];
  openSettings: [];
  openConnection: [];
  openDevices: [];
  openHealth: [];
  compactUi: [];
}>();

const navOpen = ref(false);
const canCompact = isMacPlatform;
const shortcutHint = searchShortcutLabel;
const healthTone = computed(() =>
  globalHealthSummary.value.state === "error"
    ? "danger"
    : globalHealthSummary.value.state === "warning"
      ? "warning"
      : globalHealthSummary.value.state === "healthy"
        ? "success"
        : "neutral",
);
const mcpRunning = computed(() => globalMcpRuntimeState.value === "running");
</script>

<template>
  <div class="ui-app-shell">
    <aside class="ui-sidebar" :class="{ 'is-open': navOpen }">
      <div class="ui-brand" data-tauri-drag-region>
        <img :src="appIcon" alt="" />
        <div>
          <strong>Coding Tools MCP</strong>
          <small class="inline-flex items-center gap-1.5">
            <span
              class="h-1.5 w-1.5 rounded-full"
              :class="mcpRunning ? 'bg-[var(--ui-success)] ui-status-dot is-pulsing' : 'bg-[var(--ui-text-muted)]/60'"
            />
            <span>{{ mcpRunning ? t("shell.status.mcpRunning") : t("shell.status.workbench") }}</span>
          </small>
        </div>
        <ThemeToggle />
        <button
          type="button"
          class="ui-mobile-menu"
          :aria-label="t('shell.nav.expandAria')"
          :aria-expanded="navOpen"
          @click="navOpen = !navOpen"
        >
          <Menu :size="18" />
        </button>
      </div>

      <!-- Persistent Global Search Trigger -->
      <div class="px-1.5 pb-1.5 pt-1">
        <button
          type="button"
          :aria-label="t('shell.search.ariaLabel')"
          class="flex h-8.5 w-full items-center justify-between gap-2 rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-3 text-xs text-[var(--ui-text-muted)] transition hover:border-[var(--ui-line-strong)] hover:bg-[var(--ui-surface-hover)] hover:text-[var(--ui-text)]"
          @click="emit('openSearch'); navOpen = false"
        >
          <span class="inline-flex min-w-0 items-center gap-2 truncate">
            <Search :size="13.5" class="shrink-0 text-[var(--ui-accent)]" />
            <span class="truncate">{{ t("shell.search.label") }}</span>
          </span>
          <kbd class="shrink-0 rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface)] px-1.5 py-0.5 font-mono text-[10.5px] text-[var(--ui-text-muted)]">
            {{ shortcutHint }}
          </kbd>
        </button>
      </div>

      <nav class="ui-sidebar-body" :aria-label="t('shell.nav.mainAria')">
        <button
          type="button"
          class="ui-nav-link"
          :class="{ active: dashboardActive }"
          :aria-current="dashboardActive ? 'page' : undefined"
          @click="emit('openDashboard'); navOpen = false"
        >
          <LayoutDashboard :size="17" />
          <span>{{ t("shell.nav.dashboard") }}</span>
        </button>
        <button
          type="button"
          class="ui-nav-link"
          :class="{ active: connectionActive }"
          :aria-current="connectionActive ? 'page' : undefined"
          @click="emit('openConnection'); navOpen = false"
        >
          <PlugZap :size="17" />
          <span>{{ t("shell.nav.connectClients") }}</span>
        </button>
        <button type="button" class="ui-nav-link" :class="{ active: devicesActive }" :aria-current="devicesActive ? 'page' : undefined" @click="emit('openDevices'); navOpen = false">
          <Monitor :size="17" />
          <span>{{ t("shell.nav.devices") }}</span>
        </button>

        <div class="ui-sidebar-section">
          <span class="inline-flex items-center gap-1.5">
            <span>{{ t("shell.nav.myProjects") }}</span>
            <span
              v-if="workspaces.length"
              class="rounded-full bg-[var(--ui-surface-subtle)] px-1.5 py-0.5 text-[10.5px] font-medium tabular-nums text-[var(--ui-text-muted)]"
            >
              {{ workspaces.length }}
            </span>
          </span>
          <button
            type="button"
            class="ui-icon-button h-7 w-7"
            :title="t('shell.nav.addWorkspace')"
            :aria-label="t('shell.nav.addWorkspace')"
            @click="emit('addWorkspace')"
          >
            <Plus :size="15" />
          </button>
        </div>

        <div v-if="workspaces.length >= 6" class="relative mb-1.5 px-1">
          <Search :size="12" class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 text-[var(--ui-text-muted)]" />
          <input
            v-model="workspaceFilter"
            type="text"
            :aria-label="t('shell.nav.filterWorkspacesAria')"
            :placeholder="t('shell.nav.filterWorkspacesPlaceholder')"
            class="h-7 w-full rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] pl-7 pr-6 text-xs text-[var(--ui-text)] outline-none transition focus:border-[var(--ui-accent)] focus:bg-[var(--ui-surface-raised)]"
          />
          <button
            v-if="workspaceFilter"
            type="button"
            class="absolute right-2.5 top-1/2 -translate-y-1/2 text-[var(--ui-text-muted)] hover:text-[var(--ui-text)]"
            :aria-label="t('shell.nav.clearFilterAria')"
            @click="workspaceFilter = ''"
          >
            <X :size="12" />
          </button>
        </div>

        <div class="space-y-0.5" @click="navOpen = false">
          <slot name="sidebar" />
        </div>
      </nav>

      <div class="ui-sidebar-footer">
        <button
          type="button"
          class="ui-nav-link"
          :class="{ active: auditActive }"
          :aria-current="auditActive ? 'page' : undefined"
          @click="emit('openAudit'); navOpen = false"
        >
          <ClipboardList :size="15" />
          <span>{{ t("shell.nav.auditLogs") }}</span>
        </button>
        <button
          type="button"
          class="ui-health-link"
          :class="`is-${healthTone}`"
          @click="emit('openHealth'); navOpen = false"
        >
          <div class="grid h-8 w-8 shrink-0 place-items-center rounded-full bg-[var(--ui-surface)]">
            <Activity :size="15" />
          </div>
          <span class="min-w-0 flex-1">
            <strong class="truncate">{{ t("shell.health.status", { label: globalHealthSummary.label }) }}</strong>
            <small class="truncate">{{ t("shell.health.viewDetails") }}</small>
          </span>
        </button>

        <button
          type="button"
          class="ui-nav-link"
          :class="{ active: settingsActive }"
          @click="emit('openSettings'); navOpen = false"
        >
          <Settings :size="17" />
          <span class="flex-1">{{ t("shell.nav.appSettings") }}</span>
          <span class="font-mono text-[11px] text-[var(--ui-text-muted)]">v{{ APP_VERSION }}</span>
        </button>

        <button
          v-if="canCompact"
          type="button"
          class="ui-nav-link"
          :title="t('shell.compact.tooltip')"
          @click="emit('compactUi'); navOpen = false"
        >
          <Minimize2 :size="16" />
          <span>{{ t("shell.compact.label") }}</span>
        </button>
      </div>
    </aside>

    <main class="ui-main">
      <slot />
    </main>
  </div>
</template>
