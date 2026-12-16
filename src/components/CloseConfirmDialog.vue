<script setup lang="ts">
import ModalDialog from "./ui/ModalDialog.vue";
import BaseButton from "./ui/BaseButton.vue";
import { ref } from "vue";
import { enterCompactMode, hideToTray, quitApp } from "$lib/api/window-chrome";
import { isMacPlatform } from "$lib/platform";
import { showToast } from "$lib/stores/toast";

const open = defineModel<boolean>("open", { default: false });
const busy = ref(false);
const canCompact = isMacPlatform;

async function run(action: "hide" | "compact" | "quit") {
  if (busy.value) return;
  busy.value = true;
  try {
    if (action === "hide") await hideToTray();
    else if (action === "compact") await enterCompactMode();
    else await quitApp();
    open.value = false;
  } catch (error) {
    showToast(String(error), { title: "Action failed", kind: "error" });
  } finally {
    busy.value = false;
  }
}
</script>

<template><ModalDialog :open="open" title="Close Coding Tools MCP?" :description="canCompact ? 'Compact mode frees main window memory while keeping MCP running; restore from the menu bar icon.' : 'Hide to the tray to keep MCP running, or quit to close the app.'" :dismissible="!busy" @close="open=false"><div class="ui-actions justify-end flex-wrap"><BaseButton variant="ghost" :disabled="busy" @click="open=false">Cancel</BaseButton><BaseButton variant="secondary" :busy="busy" @click="run('hide')">Hide Only</BaseButton><BaseButton v-if="canCompact" variant="secondary" :busy="busy" @click="run('compact')">Compact Mode</BaseButton><BaseButton :busy="busy" @click="run('quit')">Quit App</BaseButton></div></ModalDialog></template>
