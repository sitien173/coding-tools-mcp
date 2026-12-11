<script setup lang="ts">
import { ref } from "vue";
import PageShell from "../components/ui/PageShell.vue";
import PageHeader from "../components/ui/PageHeader.vue";
import GlassCard from "../components/ui/GlassCard.vue";
import BaseButton from "../components/ui/BaseButton.vue";
import TextField from "../components/ui/TextField.vue";
import SelectField from "../components/ui/SelectField.vue";
import TextAreaField from "../components/ui/TextAreaField.vue";
import StatusPill from "../components/ui/StatusPill.vue";
import SegmentedControl from "../components/ui/SegmentedControl.vue";
import ToggleSwitch from "../components/ui/ToggleSwitch.vue";
import EmptyState from "../components/ui/EmptyState.vue";
import SaveBar from "../components/ui/SaveBar.vue";
import ModalDialog from "../components/ui/ModalDialog.vue";
import PalettePicker from "../components/settings/PalettePicker.vue";
import { t } from "$lib/i18n";

const text = ref(t("gallery.sample.draft"));
const option = ref("one");
const mode = ref("direct");
const on = ref(true);
const modal = ref(false);
</script>

<template>
  <section class="page-scroll">
    <PageShell>
      <PageHeader
        :kicker="t('gallery.header.kicker')"
        :title="t('gallery.header.title')"
        :description="t('gallery.header.description')"
      />

      <div class="ui-bento-grid">
        <GlassCard variant="focal">
          <div class="ui-section-heading">
            <div>
              <h2>{{ t("gallery.palette.title") }}</h2>
              <p>{{ t("gallery.palette.description") }}</p>
            </div>
          </div>
          <PalettePicker />
        </GlassCard>

        <GlassCard>
          <div class="ui-section-heading">
            <div>
              <h2>{{ t("gallery.buttons.title") }}</h2>
              <p>{{ t("gallery.buttons.description") }}</p>
            </div>
          </div>
          <div class="ui-actions">
            <BaseButton @click="modal = true">{{ t("gallery.buttons.primary") }}</BaseButton>
            <BaseButton variant="secondary">{{ t("gallery.buttons.secondary") }}</BaseButton>
            <BaseButton variant="ghost">{{ t("gallery.buttons.ghost") }}</BaseButton>
            <BaseButton variant="danger">{{ t("gallery.buttons.danger") }}</BaseButton>
            <BaseButton disabled>{{ t("gallery.buttons.disabled") }}</BaseButton>
            <BaseButton busy>{{ t("gallery.buttons.busy") }}</BaseButton>
          </div>
          <div class="ui-actions mt-4">
            <StatusPill
              v-for="status in ['running', 'blocked', 'awaiting_acceptance', 'completed', 'stopped', 'unknown']"
              :key="status"
              :status="status"
            />
          </div>
        </GlassCard>
      </div>

      <GlassCard class="ui-stack">
        <div class="ui-section-heading">
          <div>
            <h2>{{ t("gallery.forms.title") }}</h2>
            <p>{{ t("gallery.forms.description") }}</p>
          </div>
        </div>
        <div class="ui-two-col">
          <TextField v-model="text" :label="t('gallery.forms.textLabel')" :hint="t('gallery.forms.textHint')" />
          <TextField :label="t('gallery.forms.errorLabel')" :error="t('gallery.forms.errorMessage')" />
        </div>
        <div class="ui-two-col">
          <SelectField
            v-model="option"
            :label="t('gallery.forms.selectLabel')"
            :options="[
              { value: 'one', label: t('gallery.forms.selectOption1') },
              { value: 'two', label: t('gallery.forms.selectOption2') },
            ]"
          />
          <div>
            <span class="mb-1.5 block text-xs font-medium text-[var(--ui-text-secondary)]">{{ t("gallery.forms.segmentedLabel") }}</span>
            <SegmentedControl
              v-model="mode"
              :items="[
                { value: 'direct', label: t('gallery.forms.segDirect') },
                { value: 'plan', label: t('gallery.forms.segPlan') },
                { value: 'goal', label: t('gallery.forms.segGoal') },
              ]"
            />
          </div>
        </div>
        <TextAreaField v-model="text" :label="t('gallery.forms.textareaLabel')" />
        <div class="ui-inset p-4">
          <ToggleSwitch v-model="on" :label="t('gallery.forms.switchLabel')" :description="t('gallery.forms.switchDesc')" />
        </div>
        <SaveBar dirty />
        <EmptyState :title="t('gallery.forms.emptyTitle')" :description="t('gallery.forms.emptyDesc')">
          <BaseButton variant="secondary">{{ t("gallery.forms.emptyAction") }}</BaseButton>
        </EmptyState>
      </GlassCard>

      <ModalDialog :open="modal" :title="t('gallery.modal.title')" :description="t('gallery.modal.description')" @close="modal = false">
        <div class="flex justify-end">
          <BaseButton @click="modal = false">{{ t("gallery.modal.done") }}</BaseButton>
        </div>
      </ModalDialog>
    </PageShell>
  </section>
</template>
