import { ref, type Ref } from "vue";
import { en, type MessageKey } from "../locales/en";
import { zhCN } from "../locales/zh-CN";

export type Locale = "en" | "zh-CN";

const LOCALE_STORAGE_KEY = "coding-tools-locale";
const DEFAULT_LOCALE: Locale = "en";

const MESSAGES: Record<Locale, Record<MessageKey, string>> = {
  en,
  "zh-CN": zhCN,
};

function readInitialLocale(): Locale {
  try {
    const saved = localStorage.getItem(LOCALE_STORAGE_KEY);
    if (saved === "zh-CN" || saved === "en") return saved;
  } catch (error) {
    console.warn("[i18n] failed to read saved locale:", error);
  }
  return DEFAULT_LOCALE;
}

function applyDocumentLang(next: Locale): void {
  if (typeof document !== "undefined") {
    document.documentElement.lang = next;
  }
}

export const locale: Ref<Locale> = ref(readInitialLocale());
applyDocumentLang(locale.value);

export function setLocale(next: Locale): void {
  locale.value = next;
  applyDocumentLang(next);
  try {
    localStorage.setItem(LOCALE_STORAGE_KEY, next);
  } catch (error) {
    console.warn("[i18n] failed to persist locale:", error);
  }
}

export function t(key: MessageKey, params?: Record<string, string | number>): string {
  const active = MESSAGES[locale.value];
  const raw = active?.[key] || en[key] || String(key);
  if (!params) return raw;
  return raw.replace(/\{(\w+)\}/g, (match, name: string) =>
    Object.hasOwn(params, name) && params[name] !== undefined ? String(params[name]) : match,
  );
}
