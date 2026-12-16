<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from "vue";
import { Check, ChevronDown, Copy, History } from "@lucide/vue";
import BaseButton from "../ui/BaseButton.vue";
import { showToast } from "$lib/stores/toast";

const sessionPrompt = computed(() => "You do not need to force-call history_session_bootstrap; handle the current task directly.\nIf prior work records are needed, call history_session_search first, then paginate relevant raw Markdown with history_session_read—do not load the entire history into context.\nIf session recording is enabled for this workspace, call history_session_checkpoint after each turn with the raw_user_input of the request; session_key and expected_path can be omitted and the server will lazily initialize the current session.\nOnly confirm progress is saved after checkpoint returns recorded=true or ok=true; the server cannot automatically read conversation content not passed via tool arguments. Historical context can also be multi-selected and injected in the Coding Tools MCP panel.");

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
    showToast("New session starter prompt copied; paste it directly into ChatGPT.", { title: "Copied", kind: "success", duration: 2500 });
    resetTimer = setTimeout(() => { copied.value = false; }, 2000);
  } catch (error) {
    errorMessage.value = "Copy failed; select the prompt text and copy it manually.";
    showToast(String(error), { title: "Unable to copy prompt", kind: "error", duration: 6000 });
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
          <h3 id="chatgpt-session-prompt-title" class="text-sm font-semibold">ChatGPT New Session Starter Prompt</h3>
          <p class="mt-0.5 text-xs leading-5 text-[var(--ui-text-muted)]">Current sessions record by default; inject past sessions on demand from the panel.</p>
        </div>
      </div>
      <div class="flex shrink-0 gap-2">
        <BaseButton :busy="copying" @click="copyPrompt"><Check v-if="copied && !copying" :size="14" /><Copy v-else-if="!copying" :size="14" />{{ copied ? 'Copied' : 'Copy Full Prompt' }}</BaseButton>
        <BaseButton variant="secondary" :aria-expanded="expanded" aria-controls="chatgpt-session-prompt-content" @click="expanded = !expanded">{{ expanded ? 'Hide Full Prompt' : 'View Full Prompt' }}<ChevronDown :size="14" class="transition-transform" :class="expanded ? 'rotate-180' : ''" /></BaseButton>
      </div>
    </div>
    <Transition name="prompt-expand">
      <div v-if="expanded" id="chatgpt-session-prompt-content" class="mt-4 border-t border-[var(--ui-line)] pt-4">
        <pre class="whitespace-pre-wrap break-words rounded-2xl bg-[var(--ui-surface-subtle)] p-3 font-mono text-xs leading-5 text-[var(--ui-text-secondary)]">{{ sessionPrompt }}</pre>
        <p class="mt-2 text-xs leading-5 text-[var(--ui-text-muted)]">Copy and paste into a new ChatGPT session using this workspace's MCP connector.</p>
      </div>
    </Transition>
    <p v-if="errorMessage" class="mt-2 text-xs text-[var(--ui-danger)]" role="alert">{{ errorMessage }}</p>
    <span class="sr-only" aria-live="polite">{{ copied ? 'Prompt copied' : "" }}</span>
  </section>
</template>

<style scoped>
.prompt-expand-enter-active,.prompt-expand-leave-active{transition:opacity .18s ease,transform .18s ease}.prompt-expand-enter-from,.prompt-expand-leave-to{opacity:0;transform:translateY(-4px)}
</style>
