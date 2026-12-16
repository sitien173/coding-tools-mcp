import { computed, onUnmounted, ref, type Ref } from "vue";
type DraftLabel = string | (() => string);
interface Draft {
    label: DraftLabel;
    dirty: Ref<boolean>;
    save: () => Promise<boolean> | Promise<void>;
}
const drafts = new Map<symbol, Draft>();
const revision = ref(0);
const resolveLabel = (label: DraftLabel) => (typeof label === "function" ? label() : label);
export const unsavedDialogOpen = ref(false);
export const unsavedError = ref("");
export const hasUnsavedChanges = computed(() => { revision.value; return [...drafts.values()].some(d => d.dirty.value); });
export const unsavedLabels = computed(() => { revision.value; return [...drafts.values()].filter(d => d.dirty.value).map(d => resolveLabel(d.label)); });
let resolveNavigation: ((leave: boolean) => void) | null = null;
export function useUnsavedChanges(label: DraftLabel, dirty: Ref<boolean>, save: Draft["save"]) {
    const key = Symbol(resolveLabel(label));
    drafts.set(key, { label, dirty, save });
    revision.value++;
    onUnmounted(() => { drafts.delete(key); revision.value++; });
}
export async function confirmUnsavedChanges(): Promise<boolean> {
    if (!hasUnsavedChanges.value)
        return true;
    if (resolveNavigation)
        return false;
    unsavedError.value = "";
    unsavedDialogOpen.value = true;
    return new Promise(resolve => { resolveNavigation = resolve; });
}
export async function resolveUnsavedChanges(action: "save" | "discard" | "cancel") {
    if (action === "save") {
        try {
            for (const draft of drafts.values()) {
                if (draft.dirty.value && await draft.save() === false) {
                    unsavedError.value = `Failed to save ${resolveLabel(draft.label)}. Your input is preserved—retry or cancel to review field errors.`;
                    return;
                }
            }
        }
        catch (error) {
            unsavedError.value = String(error);
            return;
        }
        if (hasUnsavedChanges.value) {
            unsavedError.value = "There are still unsaved changes. Save or discard them to continue.";
            return;
        }
    }
    unsavedDialogOpen.value = false;
    resolveNavigation?.(action !== "cancel");
    resolveNavigation = null;
}
