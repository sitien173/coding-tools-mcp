<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from "vue";
import { Check, ChevronDown, Copy, History } from "@lucide/vue";
import BaseButton from "../ui/BaseButton.vue";
import { t } from "$lib/i18n";
import { showToast } from "$lib/stores/toast";

const sessionPrompt = computed(() => t("workspace.sessionPrompt.body"));

const copying = ref(false);
const copied = ref(false);
const expanded = ref(false);
const errorMessage = ref("");
let resetTimer: ReturnType<typeof setTimeout> | undefined;

async function copyPrompt() {
  if (copying.value) return;
  copying.value = true;
  copied.value = false;
  errorMessage.value = "";
  if (resetTimer) clearTimeout(resetTimer);
  try {
    await navigator.clipboard.writeText(sessionPrompt.value);
    copied.value = true;
    showToast(t("workspace.sessionPrompt.toastCopiedBody"), { title: t("workspace.sessionPrompt.toastCopiedTitle"), kind: "success", duration: 2500 });
    resetTimer = setTimeout(() => { copied.value = false; }, 2000);
  } catch (error) {
    errorMessage.value = t("workspace.sessionPrompt.copyError");
    showToast(String(error), { title: t("workspace.sessionPrompt.toastCopyFailedTitle"), kind: "error", duration: 6000 });
  } finally {
    copying.value = false;
  }
}

onBeforeUnmount(() => {
  if (resetTimer) clearTimeout(resetTimer);
});
</script>

<template>
  <section class="ui-inset p-4" aria-labelledby="chatgpt-session-prompt-title">
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div class="flex min-w-0 items-center gap-3">
        <span class="flex h-10 w-10 shrink-0 items-center justify-center rounded-2xl bg-[var(--ui-accent-soft)] text-[var(--ui-accent)]"><History :size="17" /></span>
        <div class="min-w-0">
          <h3 id="chatgpt-session-prompt-title" class="text-sm font-semibold">{{ t("workspace.sessionPrompt.title") }}</h3>
          <p class="mt-0.5 text-xs leading-5 text-[var(--ui-text-muted)]">{{ t("workspace.sessionPrompt.subtitle") }}</p>
        </div>
      </div>
      <div class="flex shrink-0 gap-2">
        <BaseButton :busy="copying" @click="copyPrompt"><Check v-if="copied && !copying" :size="14" /><Copy v-else-if="!copying" :size="14" />{{ copied ? t("common.copied") : t("workspace.sessionPrompt.copyFull") }}</BaseButton>
        <BaseButton variant="secondary" :aria-expanded="expanded" aria-controls="chatgpt-session-prompt-content" @click="expanded = !expanded">{{ expanded ? t("workspace.sessionPrompt.collapse") : t("workspace.sessionPrompt.expand") }}<ChevronDown :size="14" class="transition-transform" :class="expanded ? 'rotate-180' : ''" /></BaseButton>
      </div>
    </div>
    <Transition name="prompt-expand">
      <div v-if="expanded" id="chatgpt-session-prompt-content" class="mt-4 border-t border-[var(--ui-line)] pt-4">
        <pre class="whitespace-pre-wrap break-words rounded-2xl bg-[var(--ui-surface-subtle)] p-3 font-mono text-xs leading-5 text-[var(--ui-text-secondary)]">{{ sessionPrompt }}</pre>
        <p class="mt-2 text-xs leading-5 text-[var(--ui-text-muted)]">{{ t("workspace.sessionPrompt.expandedHint") }}</p>
      </div>
    </Transition>
    <p v-if="errorMessage" class="mt-2 text-xs text-[var(--ui-danger)]" role="alert">{{ errorMessage }}</p>
    <span class="sr-only" aria-live="polite">{{ copied ? t("workspace.sessionPrompt.copiedSr") : "" }}</span>
  </section>
</template>

<style scoped>
.prompt-expand-enter-active,.prompt-expand-leave-active{transition:opacity .18s ease,transform .18s ease}.prompt-expand-enter-from,.prompt-expand-leave-to{opacity:0;transform:translateY(-4px)}
</style>
