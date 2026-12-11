import { locale, t, type Locale } from "./i18n";

type DateFormatKind = "fullDateTime" | "shortDateTime" | "shortMonthDay" | "timeOnly";

const DATE_FORMAT_OPTIONS: Record<DateFormatKind, Intl.DateTimeFormatOptions> = {
  fullDateTime: {
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hour12: false,
  },
  shortDateTime: {
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  },
  shortMonthDay: {
    month: "2-digit",
    day: "2-digit",
  },
  timeOnly: {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hour12: false,
  },
};

const dateFormatters = new Map<string, Intl.DateTimeFormat>();
const compactNumberFormatters = new Map<Locale, Intl.NumberFormat>();

function getDateFormatter(kind: DateFormatKind, activeLocale: Locale = locale.value): Intl.DateTimeFormat {
  const cacheKey = `${activeLocale}:${kind}`;
  let formatter = dateFormatters.get(cacheKey);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(activeLocale, DATE_FORMAT_OPTIONS[kind]);
    dateFormatters.set(cacheKey, formatter);
  }
  return formatter;
}

function getCompactNumberFormatter(activeLocale: Locale = locale.value): Intl.NumberFormat {
  let formatter = compactNumberFormatters.get(activeLocale);
  if (!formatter) {
    formatter = new Intl.NumberFormat(activeLocale, {
      notation: "compact",
      maximumFractionDigits: 1,
    });
    compactNumberFormatters.set(activeLocale, formatter);
  }
  return formatter;
}

function toValidDate(value: string | number | Date): Date | null {
  const date = value instanceof Date ? value : new Date(value);
  return Number.isNaN(date.getTime()) ? null : date;
}

export function formatFullDateTime(value: string | number | Date): string {
  const date = toValidDate(value);
  return date ? getDateFormatter("fullDateTime").format(date) : String(value);
}

export function formatShortDateTime(value: string | number | Date): string {
  const date = toValidDate(value);
  return date ? getDateFormatter("shortDateTime").format(date) : String(value);
}

export function formatShortMonthDay(value: string | number | Date): string {
  const date = toValidDate(value);
  return date ? getDateFormatter("shortMonthDay").format(date) : String(value);
}

export function formatTimeOnly(value: string | number | Date): string {
  const date = toValidDate(value);
  return date ? getDateFormatter("timeOnly").format(date) : String(value);
}

export function formatCompactNumber(value: number): string {
  return getCompactNumberFormatter().format(value);
}

export function formatRelativeTime(timestampMs: number): string {
  const diffSec = Math.floor((Date.now() - timestampMs) / 1000);
  if (diffSec < 15) return t("time.justNow");
  if (diffSec < 60) return t("time.secondsAgo", { n: diffSec });
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return t("time.minutesAgo", { n: diffMin });
  const diffHours = Math.floor(diffMin / 60);
  if (diffHours < 24) return t("time.hoursAgo", { n: diffHours });
  const diffDays = Math.floor(diffHours / 24);
  if (diffDays < 30) return t("time.daysAgo", { n: diffDays });
  return formatShortMonthDay(timestampMs);
}

export function formatDuration(durationMs: number): string {
  if (durationMs < 1000) return `${durationMs} ms`;
  return `${(durationMs / 1000).toFixed(durationMs < 10_000 ? 2 : 1)} s`;
}

export function formatBytes(bytes: number | null | undefined): string {
  if (!bytes || bytes <= 0) return "0 B";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function formatErrorMessage(error: unknown): string {
  if (error instanceof Error) return error.message || String(error);
  if (typeof error === "string") return error;
  return String(error);
}
