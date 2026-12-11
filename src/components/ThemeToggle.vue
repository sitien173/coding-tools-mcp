<script setup lang="ts">
import { Moon, Sun } from "@lucide/vue";
import { onMounted, onUnmounted, ref } from "vue";
import { APP_EVENTS } from "$lib/events";
import { t } from "$lib/i18n";

const dark = ref(false);

function applyTheme(nextDark: boolean) {
  dark.value = nextDark;
  const theme = nextDark ? "dark" : "light";
  document.documentElement.dataset.theme = theme;
  document.documentElement.classList.toggle("dark", nextDark);
  try {
    localStorage.setItem("coding-tools-theme", theme);
  } catch (error) {
    console.warn("[ThemeToggle] failed to persist theme:", error);
  }
}

function handleToggleEvent() {
  applyTheme(!dark.value);
}

onMounted(() => {
  let saved: string | null = null;
  try {
    saved = localStorage.getItem("coding-tools-theme");
  } catch (error) {
    console.warn("[ThemeToggle] failed to read saved theme:", error);
  }
  const initialDark = saved !== "light";
  applyTheme(initialDark);
  window.addEventListener(APP_EVENTS.TOGGLE_THEME, handleToggleEvent);
});

onUnmounted(() => {
  window.removeEventListener(APP_EVENTS.TOGGLE_THEME, handleToggleEvent);
});
</script>

<template>
  <button
    type="button"
    class="ui-icon-button"
    :aria-label="dark ? t('theme.switchToLight') : t('theme.switchToDark')"
    :title="dark ? t('theme.switchToLight') : t('theme.switchToDark')"
    @click="applyTheme(!dark)"
  >
    <Sun v-if="dark" :size="14" />
    <Moon v-else :size="14" />
  </button>
</template>
