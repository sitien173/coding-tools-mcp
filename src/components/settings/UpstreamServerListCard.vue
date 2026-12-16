<script setup lang="ts">
import { computed } from "vue";
import {
  AlertTriangle,
  Pencil,
  PlugZap,
  RefreshCw,
  SlidersHorizontal,
  Trash2,
} from "@lucide/vue";
import BaseButton from "$src/components/ui/BaseButton.vue";
import EmptyState from "$src/components/ui/EmptyState.vue";
import GlassCard from "$src/components/ui/GlassCard.vue";
import SegmentedControl from "$src/components/ui/SegmentedControl.vue";
import StatusPill from "$src/components/ui/StatusPill.vue";
import ToggleSwitch from "$src/components/ui/ToggleSwitch.vue";
import type { UpstreamExposeMode, UpstreamServerOverviewDto } from "$lib/api/upstream-mcp";
import { transportLabel, upstreamStatusForPill } from "$lib/upstream-mcp/use-upstream-mcp";

defineProps<{
  servers: UpstreamServerOverviewDto[];
  globalEnabled: boolean;
  busyServerId: string | null;
  testingServerId: string | null;
  directWarningThreshold: number;
  advanced?: boolean;
}>();

const emit = defineEmits<{
  create: [];
  "open-import": [tab: "scan" | "json"];
  edit: [item: UpstreamServerOverviewDto];
  delete: [item: UpstreamServerOverviewDto];
  "toggle-enabled": [item: UpstreamServerOverviewDto, enabled: boolean];
  "switch-mode": [item: UpstreamServerOverviewDto, mode: UpstreamExposeMode];
  "test-sync": [item: UpstreamServerOverviewDto];
  "open-tools": [item: UpstreamServerOverviewDto];
}>();

const MODE_OPTIONS = computed(() => [
  { value: "direct", label: "Direct" },
  { value: "proxy", label: "Proxy" },
]);

function targetSummary(item: UpstreamServerOverviewDto): string {
  const t = item.config.transport;
  if (t.type === "stdio") {
    return t.args.length ? `${t.command} ${t.args.join(" ")}` : t.command;
  }
  return t.url;
}

function secretCount(item: UpstreamServerOverviewDto): number {
  const t = item.config.transport;
  if (t.type === "stdio") return t.secretEnvKeys.length;
  return t.secretHeaderKeys.length + (t.hasBearerToken ? 1 : 0);
}
</script>

<template>
  <GlassCard v-if="!servers.length">
    <EmptyState
      title="No upstream MCP servers mounted yet"
      description="Aggregate local Stdio or remote HTTP / SSE MCP servers into Coding Tools MCP so AI clients only need a single entry point."
    >
      <template #icon>
        <PlugZap :size="24" />
      </template>
      <div class="mt-4 flex flex-wrap items-center justify-center gap-2">
        <BaseButton variant="primary" size="sm" @click="emit('open-import', 'scan')">
          Scan Local Clients
        </BaseButton>
        <BaseButton variant="secondary" size="sm" @click="emit('open-import', 'json')">
          Paste mcpServers JSON
        </BaseButton>
        <BaseButton variant="ghost" size="sm" @click="emit('create')">
          Add Manually
        </BaseButton>
      </div>
    </EmptyState>
  </GlassCard>

  <div v-else class="space-y-3">
    <GlassCard
      v-for="item in servers"
      :key="item.config.id"
      :padded="false"
      class="overflow-hidden transition-opacity"
      :class="{ 'opacity-65': !globalEnabled || !item.config.enabled }"
    >
      <div class="flex flex-col gap-3 p-4 sm:p-5">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div class="min-w-0 flex-1 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <h3 class="text-[15px] font-semibold text-[var(--ui-text)]">
                {{ item.config.name }}
              </h3>
              <span
                v-if="advanced"
                class="rounded-md bg-[var(--ui-accent-soft)] px-1.5 py-0.5 font-mono text-[11px] font-semibold text-[var(--ui-accent)]"
                title="Tool name prefix alias"
              >
                {{ item.config.alias }}
              </span>
              <span
                v-if="advanced"
                class="rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-2 py-0.5 text-[11px] text-[var(--ui-text-secondary)]"
              >
                {{ transportLabel(item.config.transport.type) }}
              </span>
              <StatusPill
                :status="upstreamStatusForPill(item.runtime.status).status"
                :label="upstreamStatusForPill(item.runtime.status).label"
              />
              <span
                v-if="advanced && item.runtime.lastLatencyMs !== null"
                class="font-mono text-[11px] text-[var(--ui-text-muted)]"
              >
                {{ item.runtime.lastLatencyMs }} ms
              </span>
              <span
                v-if="secretCount(item) > 0"
                class="rounded-full bg-[var(--ui-surface-subtle)] px-2 py-0.5 text-[11px] text-[var(--ui-text-muted)]"
              >
                {{ `${secretCount(item)} encrypted credential(s)` }}
              </span>
            </div>

            <p v-if="advanced" class="truncate font-mono text-xs text-[var(--ui-text-muted)]" :title="targetSummary(item)">
              {{ targetSummary(item) }}
            </p>
            <p v-if="item.config.description" class="text-xs text-[var(--ui-text-secondary)]">
              {{ item.config.description }}
            </p>
          </div>

          <div class="flex shrink-0 items-center gap-3">
            <SegmentedControl
              v-if="advanced"
              :items="MODE_OPTIONS"
              :model-value="item.config.exposeMode"
              :disabled="busyServerId === item.config.id"
              aria-label="Switch exposure mode"
              @update:model-value="emit('switch-mode', item, $event as UpstreamExposeMode)"
            />
            <ToggleSwitch
              :model-value="item.config.enabled"
              :disabled="busyServerId === item.config.id"
              @update:model-value="emit('toggle-enabled', item, $event)"
            />
          </div>
        </div>

        <div
          v-if="item.runtime.lastError"
          class="flex items-start gap-2 rounded-[var(--ui-radius-control)] border border-[var(--ui-danger)]/25 bg-[var(--ui-danger-soft)] px-3 py-2 text-xs text-[var(--ui-danger)]"
          role="alert"
        >
          <AlertTriangle :size="14" class="mt-0.5 shrink-0" />
          <span class="min-w-0 break-all">{{ item.runtime.lastError }}</span>
        </div>

        <div
          v-else-if="
            item.config.enabled &&
            item.config.exposeMode === 'direct' &&
            directWarningThreshold > 0 &&
            item.enabledToolCount > directWarningThreshold
          "
          class="flex flex-wrap items-center justify-between gap-2 rounded-[var(--ui-radius-control)] border border-[var(--ui-warning)]/30 bg-[var(--ui-warning-soft)] px-3 py-2 text-xs text-[var(--ui-warning)]"
        >
          <span>
            {{ `This server exposes ${item.enabledToolCount} direct tools (exceeding threshold ${directWarningThreshold}). Consider switching to Proxy mode (auto-generates dedicated facade ` }}<code class="font-mono">{{ item.config.alias }}__mcp</code>) and pinning only high-frequency tools.
          </span>
          <BaseButton
            variant="secondary"
            size="sm"
            @click="emit('switch-mode', item, 'proxy')"
          >
            Switch to Proxy
          </BaseButton>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--ui-line)] pt-3">
          <div class="flex flex-wrap items-center gap-2 text-xs text-[var(--ui-text-secondary)]">
            <span v-if="item.runtime.syncedAtMs">
              Tools:
              <strong class="font-mono text-[var(--ui-text)]">
                {{ item.enabledToolCount }} / {{ item.totalToolCount }}
              </strong>
              enabled
              <span v-if="advanced && item.config.exposeMode === 'direct'" class="text-[var(--ui-text-muted)]">
                ({{ 'prefix ' }}<code class="font-mono">{{ item.config.alias }}__*</code>)
              </span>
              <span v-else-if="advanced" class="text-[var(--ui-text-muted)]">
                (<template v-if="item.pinnedDirectToolCount > 0"><strong class="font-mono text-[var(--ui-accent)]">{{ item.pinnedDirectToolCount }}</strong>{{ ' pinned direct + others ' }}</template>{{ 'via ' }}<code class="font-mono">{{ item.facadeToolName ?? "mcp_upstream_*" }}</code>{{ ' on demand' }})
              </span>
            </span>
            <span v-else class="text-[var(--ui-text-muted)]">
              {{ 'Tool list not synced yet; click "Test & Sync" on the right to fetch' }}
              <template v-if="advanced && item.facadeToolName">
                · Facade <code class="font-mono">{{ item.facadeToolName }}</code>
              </template>
            </span>
          </div>

          <div class="flex flex-wrap items-center gap-1.5">
            <BaseButton
              variant="secondary"
              size="sm"
              :busy="testingServerId === item.config.id"
              :disabled="busyServerId === item.config.id"
              @click="emit('test-sync', item)"
            >
              <RefreshCw v-if="testingServerId !== item.config.id" :size="13" />
              {{ 'Test & Sync' }}
            </BaseButton>
            <BaseButton
              variant="secondary"
              size="sm"
              :disabled="item.totalToolCount === 0"
              @click="emit('open-tools', item)"
            >
              <SlidersHorizontal :size="13" />
              Tool Filter
            </BaseButton>
            <BaseButton
              variant="ghost"
              size="sm"
              @click="emit('edit', item)"
            >
              <Pencil :size="13" />
              Edit
            </BaseButton>
            <BaseButton
              variant="ghost"
              size="sm"
              :disabled="busyServerId === item.config.id"
              title="Remove upstream MCP"
              @click="emit('delete', item)"
            >
              <Trash2 :size="13" class="text-[var(--ui-danger)]" />
            </BaseButton>
          </div>
        </div>
      </div>
    </GlassCard>
  </div>
</template>
