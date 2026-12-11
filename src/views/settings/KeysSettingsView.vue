<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { RefreshCw } from "@lucide/vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import GlassCard from "../../components/ui/GlassCard.vue";
import SaveBar from "../../components/ui/SaveBar.vue";
import SecretField from "../../components/SecretField.vue";
import { getSharedSecret, regenerateSharedSecret, setSharedSecrets, type SharedSecretKey } from "$lib/api/secrets";
import { t } from "$lib/i18n";
import { showToast } from "$lib/stores/toast";
import { useUnsavedChanges } from "$lib/unsaved-changes";

const SHARED_KEYS = computed<Array<{ key: SharedSecretKey; label: string; hint: string }>>(() => [
  { key: "oauth_client_id", label: "MCP OAuth Client ID", hint: t("settings.keys.oauthClientIdHint") },
  { key: "bearer_token", label: "MCP Bearer Token", hint: t("settings.keys.bearerTokenHint") },
  { key: "oauth_client_secret", label: "MCP OAuth Client Secret", hint: t("settings.keys.oauthClientSecretHint") },
  { key: "oauth_password", label: t("settings.keys.oauthPasswordLabel"), hint: t("settings.keys.oauthPasswordHint") },
  { key: "oauth_token_secret", label: "MCP Token Secret", hint: t("settings.keys.oauthTokenSecretHint") },
]);

const secrets = reactive<Partial<Record<SharedSecretKey, string>>>({});
const originals = reactive<Partial<Record<SharedSecretKey, string>>>({});
const loading = ref(true);
const saving = ref(false);
const regenerating = ref<SharedSecretKey | null>(null);
const saveConfirmOpen = ref(false);
const error = ref("");
const loaded = ref(false);
const changedKeys = computed(() => SHARED_KEYS.value.filter((item) => secrets[item.key] !== originals[item.key]));

async function load() {
  loading.value = true;
  error.value = "";
  try {
    const entries = await Promise.all(
      SHARED_KEYS.value.map(async (item) => [item.key, (await getSharedSecret(item.key)) ?? ""] as const),
    );
    for (const [key, value] of entries) {
      secrets[key] = value;
      originals[key] = value;
    }
    loaded.value = true;
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

async function regenerate(key: SharedSecretKey) {
  if (saving.value || regenerating.value) return;
  regenerating.value = key;
  try {
    secrets[key] = await regenerateSharedSecret(key);
    showToast(t("settings.keys.regeneratedToast"), { kind: "warning", duration: 7000 });
  } catch (err) {
    showToast(String(err), { title: t("settings.keys.regenerateFailed"), kind: "error" });
  } finally {
    regenerating.value = null;
  }
}

async function save() {
  if (changedKeys.value.length === 0) {
    saveConfirmOpen.value = false;
    showToast(t("settings.keys.noChanges"), { kind: "info" });
    return true;
  }
  if (saving.value || !loaded.value) return false;
  error.value = "";
  saving.value = true;
  try {
    const updates = changedKeys.value.map((item) => ({ key: item.key, value: secrets[item.key] ?? "" }));
    await setSharedSecrets(updates);
    for (const update of updates) originals[update.key] = update.value;
    saveConfirmOpen.value = false;
    showToast(t("settings.keys.saved"), { kind: "success" });
    return true;
  } catch (e) {
    error.value = String(e);
    // Close confirmation modal so the SaveBar error banner is immediately visible to the user.
    saveConfirmOpen.value = false;
    return false;
  } finally {
    saving.value = false;
  }
}

useUnsavedChanges(
  () => t("settings.keys.unsavedLabel"),
  computed(() => loaded.value && changedKeys.value.length > 0),
  save,
);

onMounted(() => {
  void load();
});
</script>

<template>
  <div class="ui-stack">
    <GlassCard class="animate-fade-in-up">
      <p v-if="loading" class="py-8 text-center text-xs text-[var(--ui-text-muted)]">{{ t("common.loading") }}</p>
      <div v-else-if="!loaded" class="ui-banner ui-banner--warning" role="alert">
        <span>{{ error }}</span>
        <BaseButton variant="secondary" @click="load">{{ t("common.retry") }}</BaseButton>
      </div>
      <div v-else class="grid gap-5">
        <div v-for="item in SHARED_KEYS" :key="item.key" class="space-y-1.5 py-1">
          <label class="block text-xs font-medium text-[var(--ui-text-secondary)]">{{ item.label }}</label>
          <div class="flex items-center gap-2">
            <SecretField v-model="secrets[item.key]" :disabled="saving" class="min-w-0 flex-1" />
            <BaseButton variant="secondary" size="md" :busy="regenerating === item.key" class="shrink-0" @click="regenerate(item.key)">
              <RefreshCw v-if="regenerating !== item.key" :size="13" />{{ t("settings.keys.regenerate") }}
            </BaseButton>
          </div>
          <span class="block text-xs leading-4 text-[var(--ui-text-muted)]">{{ t("settings.keys.eyeHint", { hint: item.hint }) }}</span>
        </div>
        <SaveBar :dirty="changedKeys.length > 0" :busy="saving" :error="error" @save="saveConfirmOpen = true" />
      </div>
    </GlassCard>
  </div>

  <ConfirmDialog
    :open="saveConfirmOpen"
    :title="t('settings.keys.confirmTitle')"
    :message="t('settings.keys.confirmMessage')"
    :detail="changedKeys.map((item) => item.label).join(t('common.listSeparator'))"
    :confirm-text="t('settings.keys.confirmButton')"
    severity="danger"
    :busy="saving"
    @confirm="save"
    @cancel="saveConfirmOpen = false"
  />
</template>
