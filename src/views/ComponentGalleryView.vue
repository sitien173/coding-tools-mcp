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

const text = ref("Editable draft");
const option = ref("one");
const mode = ref("day");
const on = ref(true);
const modal = ref(false);
</script>

<template>
  <section class="page-scroll">
    <PageShell>
      <PageHeader
        kicker="Design System 2.0 · Dev Only"
        title="Frosted Glass Component Gallery"
        description="Inspect light/dark themes, six brand palettes, three optical layers (floating glass / Bento matte card / crisp inset), and keyboard states."
      />

      <div class="ui-bento-grid">
        <GlassCard variant="focal">
          <div class="ui-section-heading">
            <div>
              <h2>Brand Accent Palette</h2>
              <p>Switch the global accent color; frosted backgrounds and card highlights respond in sync.</p>
            </div>
          </div>
          <PalettePicker />
        </GlassCard>

        <GlassCard>
          <div class="ui-section-heading">
            <div>
              <h2>{{ 'Buttons & Status Pills' }}</h2>
              <p>Pill and rounded action controls with semantic status badges.</p>
            </div>
          </div>
          <div class="ui-actions">
            <BaseButton @click="modal = true">Primary</BaseButton>
            <BaseButton variant="secondary">Secondary</BaseButton>
            <BaseButton variant="ghost">Ghost</BaseButton>
            <BaseButton variant="danger">Danger</BaseButton>
            <BaseButton disabled>Disabled</BaseButton>
            <BaseButton busy>Busy</BaseButton>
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
            <h2>{{ 'Forms, Segmented Controls & Save Bar' }}</h2>
            <p>Nested controls use concentric radii (14px / 18px / 999px) with full keyboard navigation.</p>
          </div>
        </div>
        <div class="ui-two-col">
          <TextField v-model="text" label="Text Field" hint="Crisp focus ring and helper text" />
          <TextField label="Validation Error" error="Please enter a valid configuration value" />
        </div>
        <div class="ui-two-col">
          <SelectField
            v-model="option"
            label="Select Field"
            :options="[
              { value: 'one', label: 'Option 1 · Recommended' },
              { value: 'two', label: 'Option 2 · Custom Policy' },
            ]"
          />
          <div>
            <span class="mb-1.5 block text-xs font-medium text-[var(--ui-text-secondary)]">Segmented Control</span>
            <SegmentedControl
              v-model="mode"
              :items="[
                { value: 'day', label: 'Day' },
                { value: 'week', label: 'Week' },
                { value: 'month', label: 'Month' },
              ]"
            />
          </div>
        </div>
        <TextAreaField v-model="text" label="Text Area" />
        <div class="ui-inset p-4">
          <ToggleSwitch v-model="on" label="Inset Toggle Switch" description="Applies immediately on save without restarting the local service." />
        </div>
        <SaveBar dirty />
        <EmptyState title="No records yet" description="Soft dashed frosted empty state with a clear next step.">
          <BaseButton variant="secondary">Add Record</BaseButton>
        </EmptyState>
      </GlassCard>

      <ModalDialog :open="modal" title="Frosted Modal Dialog" description="Supports Escape to close and focus trapping." @close="modal = false">
        <div class="flex justify-end">
          <BaseButton @click="modal = false">Done</BaseButton>
        </div>
      </ModalDialog>
    </PageShell>
  </section>
</template>
