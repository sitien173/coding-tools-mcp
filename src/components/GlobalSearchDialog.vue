<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { CornerDownLeft, FolderGit2, Layers, Search, SlidersHorizontal, X } from "@lucide/vue";
import type { GlobalSearchEntry, SearchCategory } from "$lib/global-search";
import { t } from "$lib/i18n";
import { searchShortcutLabel } from "$lib/platform";
import { en } from "$src/locales/en";
import { zhCN } from "$src/locales/zh-CN";

const props = defineProps<{
  open: boolean;
  entries: GlobalSearchEntry[];
}>();

const query = defineModel<string>("query", { default: "" });

const emit = defineEmits<{
  close: [];
  select: [entry: GlobalSearchEntry];
}>();

const dialogRef = ref<HTMLElement | null>(null);
const inputRef = ref<HTMLInputElement | null>(null);
const activeIndex = ref(0);
let restoreFocus: HTMLElement | null = null;

function focusableElements(): HTMLElement[] {
  if (!dialogRef.value) return [];
  return [
    ...dialogRef.value.querySelectorAll<HTMLElement>(
      'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
    ),
  ];
}

type SearchCategoryKey =
  | "search.category.workspaces"
  | "search.category.settings"
  | "search.category.pagesAndActions";

function categoryKey(category: SearchCategory): SearchCategoryKey {
  const value = String(category);
  if (
    value === zhCN["search.category.workspaces"] ||
    value === en["search.category.workspaces"] ||
    value === "search.category.workspaces"
  ) {
    return "search.category.workspaces";
  }
  if (
    value === zhCN["search.category.settings"] ||
    value === en["search.category.settings"] ||
    value === "search.category.settings"
  ) {
    return "search.category.settings";
  }
  return "search.category.pagesAndActions";
}

const groupedEntries = computed(() => {
  const order: SearchCategoryKey[] = [
    "search.category.workspaces",
    "search.category.settings",
    "search.category.pagesAndActions",
  ];
  const groups: Array<{ category: SearchCategoryKey; items: Array<{ entry: GlobalSearchEntry; flatIndex: number }> }> = [];
  let cursor = 0;
  for (const cat of order) {
    const matched = props.entries.filter((e) => categoryKey(e.category) === cat);
    if (!matched.length) continue;
    groups.push({
      category: cat,
      items: matched.map((entry) => ({ entry, flatIndex: cursor++ })),
    });
  }
  return groups;
});

const flatList = computed(() => groupedEntries.value.flatMap((g) => g.items.map((i) => i.entry)));

watch(
  () => props.open,
  async (isOpen) => {
    if (!isOpen) {
      restoreFocus?.focus();
      restoreFocus = null;
      return;
    }
    restoreFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    activeIndex.value = 0;
    await nextTick();
    inputRef.value?.focus();
    inputRef.value?.select();
  },
);

onBeforeUnmount(() => {
  restoreFocus?.focus();
  restoreFocus = null;
});

watch(query, () => {
  activeIndex.value = 0;
});

function handleKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.preventDefault();
    emit("close");
    return;
  }
  if (event.key === "Tab") {
    const items = focusableElements();
    if (!items.length) {
      event.preventDefault();
      dialogRef.value?.focus();
      return;
    }
    const first = items[0];
    const last = items[items.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
    return;
  }
  if (!flatList.value.length) return;
  if (event.key === "ArrowDown") {
    event.preventDefault();
    activeIndex.value = (activeIndex.value + 1) % flatList.value.length;
  } else if (event.key === "ArrowUp") {
    event.preventDefault();
    activeIndex.value = (activeIndex.value - 1 + flatList.value.length) % flatList.value.length;
  } else if (event.key === "Enter") {
    event.preventDefault();
    const chosen = flatList.value[activeIndex.value];
    if (chosen) emit("select", chosen);
  }
}

function categoryIcon(category: SearchCategoryKey) {
  if (category === "search.category.workspaces") return FolderGit2;
  if (category === "search.category.settings") return SlidersHorizontal;
  return Layers;
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-start justify-center bg-[var(--ui-overlay-backdrop)] px-4 pt-[11vh]"
      @mousedown.self="emit('close')"
    >
      <div
        ref="dialogRef"
        role="dialog"
        aria-modal="true"
        :aria-label="t('search.dialog.ariaLabel')"
        tabindex="-1"
        class="ui-overlay w-full max-w-[640px] overflow-hidden outline-none"
        @keydown="handleKeydown"
      >
        <!-- Top Search Bar -->
        <div class="flex items-center gap-3 border-b border-[var(--ui-line)] px-4 py-3.5">
          <Search :size="18" class="shrink-0 text-[var(--ui-accent)]" />
          <input
            ref="inputRef"
            v-model="query"
            type="text"
            :aria-label="t('search.input.ariaLabel')"
            :placeholder="t('search.input.placeholder')"
            class="h-7 min-w-0 flex-1 bg-transparent text-[14.5px] text-[var(--ui-text)] outline-none placeholder:text-[var(--ui-text-muted)]"
          />
          <button
            v-if="query"
            type="button"
            class="ui-icon-button h-6 w-6"
            :aria-label="t('search.input.clearAria')"
            @click="query = ''; inputRef?.focus()"
          >
            <X :size="13" />
          </button>
          <kbd class="hidden rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-2 py-0.5 font-mono text-[11px] text-[var(--ui-text-muted)] sm:inline-block">
            ESC
          </kbd>
        </div>

        <!-- Grouped Results -->
        <div class="max-h-[58vh] overflow-y-auto p-2.5">
          <div v-if="!groupedEntries.length" class="py-12 text-center">
            <p class="text-sm font-medium text-[var(--ui-text-secondary)]">{{ t("search.empty.title", { query }) }}</p>
            <p class="mt-1 text-xs text-[var(--ui-text-muted)]">{{ t("search.empty.hint") }}</p>
          </div>

          <div v-for="group in groupedEntries" :key="group.category" class="mb-3 last:mb-0">
            <div class="px-3 pb-1.5 pt-1 text-[11px] font-semibold tracking-wider text-[var(--ui-text-muted)]">
              {{ t(group.category) }}
            </div>
            <div class="space-y-0.5">
              <button
                v-for="item in group.items"
                :key="item.entry.id"
                type="button"
                class="flex w-full items-center justify-between gap-3 rounded-[var(--ui-radius-control)] px-3 py-2.5 text-left transition duration-100"
                :class="
                  item.flatIndex === activeIndex
                    ? 'bg-[var(--ui-accent-soft)] text-[var(--ui-text)]'
                    : 'text-[var(--ui-text-secondary)] hover:bg-[var(--ui-surface-hover)] hover:text-[var(--ui-text)]'
                "
                @mouseenter="activeIndex = item.flatIndex"
                @click="emit('select', item.entry)"
              >
                <div class="flex min-w-0 flex-1 items-center gap-3">
                  <div
                    class="grid h-8 w-8 shrink-0 place-items-center rounded-[11px] border border-[var(--ui-line)]"
                    :class="
                      item.flatIndex === activeIndex
                        ? 'bg-[var(--ui-surface-raised)] text-[var(--ui-accent)]'
                        : 'bg-[var(--ui-surface-subtle)] text-[var(--ui-text-muted)]'
                    "
                  >
                    <component :is="categoryIcon(group.category)" :size="15" />
                  </div>
                  <div class="min-w-0 flex-1">
                    <div class="flex items-center gap-2">
                      <strong class="truncate text-[13.5px] font-semibold text-[var(--ui-text)]">
                        {{ item.entry.title }}
                      </strong>
                      <span
                        v-if="item.entry.badge"
                        class="shrink-0 rounded-full border border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-2 py-0.5 text-[10.5px] font-medium text-[var(--ui-text-muted)]"
                      >
                        {{ item.entry.badge }}
                      </span>
                    </div>
                    <p class="mt-0.5 truncate text-xs text-[var(--ui-text-muted)]">
                      {{ item.entry.subtitle }}
                    </p>
                  </div>
                </div>

                <span
                  class="inline-flex shrink-0 items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium"
                  :class="
                    item.flatIndex === activeIndex
                      ? 'bg-[var(--ui-surface-raised)] text-[var(--ui-accent)]'
                      : 'text-[var(--ui-text-muted)] opacity-60'
                  "
                >
                  <CornerDownLeft :size="11" /> {{ t("search.result.open") }}
                </span>
              </button>
            </div>
          </div>
        </div>

        <!-- Footer Shortcuts Hint -->
        <div class="flex items-center justify-between border-t border-[var(--ui-line)] bg-[var(--ui-surface-subtle)] px-4 py-2 text-[11px] text-[var(--ui-text-muted)]">
          <div class="flex items-center gap-3">
            <span><kbd class="font-mono">↑↓</kbd> {{ t("search.footer.select") }}</span>
            <span><kbd class="font-mono">↵</kbd> {{ t("search.footer.open") }}</span>
            <span><kbd class="font-mono">ESC</kbd> {{ t("search.footer.close") }}</span>
          </div>
          <span>{{ t("search.footer.shortcutPrefix") }}<kbd class="font-mono">{{ searchShortcutLabel }}</kbd>{{ t("search.footer.shortcutSuffix") }}</span>
        </div>
      </div>
    </div>
  </Teleport>
</template>
