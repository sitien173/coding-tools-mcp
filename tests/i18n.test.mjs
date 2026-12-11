import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { loadTs } from "./helpers/load-ts.mjs";

const REPO_ROOT = fileURLToPath(new URL("..", import.meta.url));

function readStartLocaleInSubprocess(setupCode) {
  const script = `
    ${setupCode}
    const { loadTs } = await import("./tests/helpers/load-ts.mjs");
    const mod = await loadTs("src/lib/i18n.ts");
    process.stdout.write(JSON.stringify({
      locale: mod.locale.value,
      lang: typeof document !== "undefined" ? document.documentElement.lang : null,
    }));
  `;
  const out = execFileSync(process.execPath, ["--input-type=module", "-e", script], {
    cwd: REPO_ROOT,
    encoding: "utf8",
  });
  return JSON.parse(out);
}

test("en and zhCN dictionaries have identical key sets and required Phase 1 keys", async () => {
  const { en } = await loadTs("src/locales/en.ts");
  const { zhCN } = await loadTs("src/locales/zh-CN.ts");

  const enKeys = Object.keys(en).sort();
  const zhKeys = Object.keys(zhCN).sort();

  assert.ok(enKeys.length > 0, "en dictionary must not be empty");
  assert.deepEqual(zhKeys, enKeys);
  assert.ok("settings.general.language" in en);
  assert.ok("time.minutesAgo" in en);
});

test("t interpolates {name} placeholders and falls back to en then key", async () => {
  const { en } = await loadTs("src/locales/en.ts");
  const { zhCN } = await loadTs("src/locales/zh-CN.ts");
  const { locale, setLocale, t } = await loadTs("src/lib/i18n.ts");

  const prevLocale = locale.value;
  const origZhJustNow = zhCN["time.justNow"];
  try {
    setLocale("en");
    assert.equal(t("time.minutesAgo", { n: 5 }), "5 min ago");

    setLocale("zh-CN");
    assert.equal(t("time.minutesAgo", { n: 5 }), "5分钟前");

    // Active locale missing key falls back to en
    delete zhCN["time.justNow"];
    assert.equal(t("time.justNow"), en["time.justNow"]);

    // Active locale empty string falls back to en
    zhCN["time.justNow"] = "";
    assert.equal(t("time.justNow"), en["time.justNow"]);

    // Key missing in en too returns the key itself
    assert.equal(t("nonexistent.sample.key"), "nonexistent.sample.key");
  } finally {
    zhCN["time.justNow"] = origZhJustNow;
    setLocale(prevLocale);
  }
});

test("start locale defaults to en when localStorage is empty, unknown, or throws, and honors zh-CN", () => {
  // No localStorage defined in Node
  assert.equal(readStartLocaleInSubprocess("").locale, "en");

  // Empty localStorage
  assert.equal(
    readStartLocaleInSubprocess(`
      globalThis.localStorage = { getItem: () => null, setItem: () => {} };
    `).locale,
    "en",
  );

  // Unknown stored value
  assert.equal(
    readStartLocaleInSubprocess(`
      globalThis.localStorage = { getItem: () => "fr", setItem: () => {} };
    `).locale,
    "en",
  );

  // Throwing localStorage
  assert.equal(
    readStartLocaleInSubprocess(`
      globalThis.localStorage = {
        getItem: () => { throw new Error("storage blocked"); },
        setItem: () => {},
      };
    `).locale,
    "en",
  );

  // Saved zh-CN
  assert.equal(
    readStartLocaleInSubprocess(`
      globalThis.localStorage = { getItem: (k) => (k === "coding-tools-locale" ? "zh-CN" : null), setItem: () => {} };
    `).locale,
    "zh-CN",
  );
});

test("setLocale updates locale ref, persists coding-tools-locale, and sets document.documentElement.lang", async () => {
  const { locale, setLocale } = await loadTs("src/lib/i18n.ts");

  const hasLocalStorage = "localStorage" in globalThis;
  const prevLocalStorage = globalThis.localStorage;
  const hasDocument = "document" in globalThis;
  const prevDocument = globalThis.document;
  const prevLocale = locale.value;

  const store = new Map();
  globalThis.localStorage = {
    getItem: (k) => store.get(k) ?? null,
    setItem: (k, v) => {
      store.set(k, String(v));
    },
  };
  globalThis.document = { documentElement: { lang: "en" } };

  try {
    setLocale("zh-CN");
    assert.equal(locale.value, "zh-CN");
    assert.equal(store.get("coding-tools-locale"), "zh-CN");
    assert.equal(globalThis.document.documentElement.lang, "zh-CN");

    setLocale("en");
    assert.equal(locale.value, "en");
    assert.equal(store.get("coding-tools-locale"), "en");
    assert.equal(globalThis.document.documentElement.lang, "en");

    // Persisting still updates locale even when localStorage.setItem throws
    globalThis.localStorage = {
      getItem: () => null,
      setItem: () => {
        throw new Error("quota exceeded");
      },
    };
    setLocale("zh-CN");
    assert.equal(locale.value, "zh-CN");
    assert.equal(globalThis.document.documentElement.lang, "zh-CN");
  } finally {
    setLocale(prevLocale);
    if (hasLocalStorage) {
      globalThis.localStorage = prevLocalStorage;
    } else {
      delete globalThis.localStorage;
    }
    if (hasDocument) {
      globalThis.document = prevDocument;
    } else {
      delete globalThis.document;
    }
  }
});

test("index.html defaults to lang='en' and GeneralSettingsView renders immediate Language SegmentedControl", async () => {
  const html = await readFile(new URL("../index.html", import.meta.url), "utf8");
  assert.match(html, /<html\b[^>]*\blang="en"/);

  const generalSettings = await readFile(new URL("../src/views/settings/GeneralSettingsView.vue", import.meta.url), "utf8");
  assert.match(generalSettings, /import SegmentedControl from/);
  assert.match(generalSettings, /settings\.general\.language/);
  assert.match(generalSettings, /value:\s*"en",\s*label:\s*"English"/);
  assert.match(generalSettings, /value:\s*"zh-CN",\s*label:\s*"简体中文"/);
  assert.match(generalSettings, /<SegmentedControl[\s\S]*?setLocale/);
});

const GUARDED_EXTENSIONS = new Set([".vue", ".ts", ".css", ".html"]);
const CHINESE_CHAR_RE = /[\u4e00-\u9fff]/;
const ALLOWED_INLINE_LOCALE_OPTION = {
  relPath: "src/views/settings/GeneralSettingsView.vue",
  pattern: /\{\s*value:\s*"zh-CN",\s*label:\s*"简体中文"\s*\}/,
};

async function collectGuardedFiles(dir, localesDir) {
  const entries = await readdir(dir, { withFileTypes: true });
  entries.sort((a, b) => a.name.localeCompare(b.name));
  const files = [];
  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (fullPath === localesDir) continue;
      files.push(...(await collectGuardedFiles(fullPath, localesDir)));
    } else if (entry.isFile() && GUARDED_EXTENSIONS.has(path.extname(entry.name))) {
      files.push(fullPath);
    }
  }
  return files;
}

test("src/ contains no hard-coded Chinese characters outside src/locales/", async () => {
  const srcDir = path.join(REPO_ROOT, "src");
  const localesDir = path.join(srcDir, "locales");
  const files = await collectGuardedFiles(srcDir, localesDir);
  assert.ok(files.length > 0, "expected guarded source files under src/");

  const offenders = [];
  for (const fullPath of files) {
    const relPath = path.relative(REPO_ROOT, fullPath).split(path.sep).join("/");
    const content = await readFile(fullPath, "utf8");
    const lines = content.split(/\r?\n/);
    let usedAllowlist = false;

    for (let index = 0; index < lines.length; index += 1) {
      let line = lines[index];
      if (!usedAllowlist && relPath === ALLOWED_INLINE_LOCALE_OPTION.relPath) {
        const stripped = line.replace(ALLOWED_INLINE_LOCALE_OPTION.pattern, "");
        if (stripped !== line) {
          usedAllowlist = true;
          line = stripped;
        }
      }
      if (CHINESE_CHAR_RE.test(line)) {
        offenders.push(`${relPath}:${index + 1}`);
      }
    }
  }

  assert.equal(
    offenders.length,
    0,
    `Found hard-coded Chinese characters outside src/locales/:\n${offenders.join("\n")}`,
  );
});
