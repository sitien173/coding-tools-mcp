<script setup lang="ts">
import BaseButton from "./BaseButton.vue";

defineProps<{
  dirty: boolean;
  busy?: boolean;
  error?: string;
  label?: string;
}>();
defineEmits<{ save: [] }>();
</script>

<template>
  <div class="ui-save-bar" :class="{ 'is-dirty': dirty && !error, 'is-error': !!error }" role="status">
    <span class="inline-flex min-w-0 items-center gap-2" :class="{ 'ui-danger font-medium': !!error }">
      <span
        class="h-2 w-2 shrink-0 rounded-full"
        :class="
          error
            ? 'bg-[var(--ui-danger)]'
            : dirty
              ? 'bg-[var(--ui-accent)] animate-pulse'
              : 'bg-[var(--ui-line-strong)]'
        "
        aria-hidden="true"
      />
      <span>{{ error || (busy ? 'Saving…' : dirty ? 'You have unsaved changes' : 'All changes saved') }}</span>
    </span>
    <BaseButton size="sm" :busy="busy" :disabled="!dirty" @click="$emit('save')">{{ label ?? 'Save Changes' }}</BaseButton>
  </div>
</template>
