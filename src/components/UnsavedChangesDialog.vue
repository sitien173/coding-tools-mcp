<script setup lang="ts">
import { ref } from "vue";
import ModalDialog from "./ui/ModalDialog.vue";
import BaseButton from "./ui/BaseButton.vue";
import { unsavedDialogOpen, unsavedLabels, unsavedError, resolveUnsavedChanges } from "$lib/unsaved-changes";
import { t } from "$lib/i18n";
const busy = ref(false);
async function choose(action: "save" | "discard" | "cancel") { if (busy.value)
    return; busy.value = true; try {
    await resolveUnsavedChanges(action);
}
finally {
    busy.value = false;
} }
</script>
<template><ModalDialog :open="unsavedDialogOpen" :title="t('unsaved.dialog.title')" :description="t('unsaved.dialog.description')" :dismissible="!busy" @close="choose('cancel')">
<p class="ui-secondary">{{ unsavedLabels.join(t('common.listSeparator')) }}</p>
<p v-if="unsavedError" class="ui-danger" role="alert">{{unsavedError}}</p>
<div class="ui-actions justify-end mt-6">
<BaseButton variant="ghost" :disabled="busy" @click="choose('cancel')">{{ t("common.cancel") }}</BaseButton>
<BaseButton variant="secondary" :disabled="busy" @click="choose('discard')">{{ t("unsaved.dialog.discard") }}</BaseButton>
<BaseButton :busy="busy" @click="choose('save')">{{ t("unsaved.dialog.saveAndLeave") }}</BaseButton>
</div>
</ModalDialog></template>
