<script setup lang="ts">
import ModalDialog from "./ui/ModalDialog.vue";
import BaseButton from "./ui/BaseButton.vue";
import { ref } from "vue";
import { enterCompactMode, hideToTray, quitApp } from "$lib/api/window-chrome";
import { isMacPlatform } from "$lib/platform";
import { showToast } from "$lib/stores/toast";
import { t } from "$lib/i18n";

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
    showToast(String(error), { title: t("common.actionFailed"), kind: "error" });
  } finally {
    busy.value = false;
  }
}
</script>

<template><ModalDialog :open="open" :title="t('dialog.closeConfirm.title')" :description="canCompact ? t('dialog.closeConfirm.descriptionCompact') : t('dialog.closeConfirm.descriptionTray')" :dismissible="!busy" @close="open=false"><div class="ui-actions justify-end flex-wrap"><BaseButton variant="ghost" :disabled="busy" @click="open=false">{{ t("common.cancel") }}</BaseButton><BaseButton variant="secondary" :busy="busy" @click="run('hide')">{{ t("dialog.closeConfirm.hideOnly") }}</BaseButton><BaseButton v-if="canCompact" variant="secondary" :busy="busy" @click="run('compact')">{{ t("shell.compact.label") }}</BaseButton><BaseButton :busy="busy" @click="run('quit')">{{ t("dialog.closeConfirm.quit") }}</BaseButton></div></ModalDialog></template>
