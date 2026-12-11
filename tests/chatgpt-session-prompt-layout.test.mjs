import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { loadTs } from "./helpers/load-ts.mjs";

test("会话启动提示词在工作区设置可找到且默认折叠，保留复制反馈", async () => {
  const settings = await readFile(new URL("../src/components/workspace/WorkspaceSettings.vue", import.meta.url), "utf8");
  const prompt = await readFile(new URL("../src/components/workspace/ChatGptSessionPrompt.vue", import.meta.url), "utf8");
  const { en } = await loadTs("src/locales/en.ts");
  const { zhCN } = await loadTs("src/locales/zh-CN.ts");

  assert.match(settings, /<ChatGptSessionPrompt\s*\/>/);
  assert.match(prompt, /expanded = ref\(false\)/);
  assert.match(prompt, /t\(["']workspace\.sessionPrompt\.expand["']\)/);
  assert.equal(en["workspace.sessionPrompt.expand"], "View Full Prompt");
  assert.equal(zhCN["workspace.sessionPrompt.expand"], "查看完整提示词");
  assert.match(prompt, /v-if="expanded"/);
  assert.match(prompt, /aria-live="polite"/);
  assert.match(prompt, /t\(["']common\.copied["']\)/);
  assert.equal(en["common.copied"], "Copied");
  assert.equal(zhCN["common.copied"], "已复制");
  assert.match(prompt, /aria-expanded="expanded"/);
});
