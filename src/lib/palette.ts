/**
 * Brand metadata and preference persistence.
 * Visual brand anchors live in palette.css; semantic surfaces, controls and state colors live in design-system.css.
 */

import type { MessageKey } from "../locales/en";
import { t } from "./i18n";

export interface PaletteDef {
  id: string;
  name: string;
  desc: string;
  /** Preview swatch colors shown in the palette picker. */
  preview: [string, string, string];
}

interface PaletteSeed {
  id: string;
  nameKey: MessageKey;
  descKey: MessageKey;
  preview: [string, string, string];
}

const PALETTE_STORAGE_KEY = "coding-tools-palette";

const PALETTE_SEEDS: PaletteSeed[] = [
  {
    id: "ocean",
    nameKey: "palette.ocean.name",
    descKey: "palette.ocean.desc",
    preview: ["#0071e3", "#5856d6", "#af52de"],
  },
  {
    id: "coral",
    nameKey: "palette.coral.name",
    descKey: "palette.coral.desc",
    preview: ["#e2574c", "#e2845c", "#d64f9e"],
  },
  {
    id: "grape",
    nameKey: "palette.grape.name",
    descKey: "palette.grape.desc",
    preview: ["#8e4ec6", "#6e56cf", "#d64f9e"],
  },
  {
    id: "emerald",
    nameKey: "palette.emerald.name",
    descKey: "palette.emerald.desc",
    preview: ["#0d9d6c", "#0ea5a4", "#3b82f6"],
  },
  {
    id: "amber",
    nameKey: "palette.amber.name",
    descKey: "palette.amber.desc",
    preview: ["#dd7d0a", "#e2574c", "#d64f9e"],
  },
  {
    id: "sakura",
    nameKey: "palette.sakura.name",
    descKey: "palette.sakura.desc",
    preview: ["#d63384", "#af52de", "#7c5cf0"],
  },
];

export const PALETTES: PaletteDef[] = PALETTE_SEEDS.map((seed) => ({
  id: seed.id,
  get name() {
    return t(seed.nameKey);
  },
  get desc() {
    return t(seed.descKey);
  },
  preview: seed.preview,
}));

const DEFAULT_PALETTE_ID = "ocean";

function getPalette(id: string | null | undefined): PaletteDef {
  return PALETTES.find((p) => p.id === id) ?? PALETTES[0];
}

export function getSavedPaletteId(): string {
  try {
    const saved = localStorage.getItem(PALETTE_STORAGE_KEY);
    if (saved && PALETTES.some((p) => p.id === saved)) return saved;
  } catch (error) {
    console.warn("[palette] failed to read saved palette:", error);
  }
  return DEFAULT_PALETTE_ID;
}

/** Apply palette: write data-palette, persist selection, and return the active palette. */
export function applyPalette(id: string): PaletteDef {
  const palette = getPalette(id);
  document.documentElement.dataset.palette = palette.id;
  try {
    localStorage.setItem(PALETTE_STORAGE_KEY, palette.id);
  } catch (error) {
    console.warn("[palette] failed to persist palette:", error);
  }
  return palette;
}

/** Called at startup to restore the previously selected palette. */
export function initPalette(): PaletteDef {
  return applyPalette(getSavedPaletteId());
}
