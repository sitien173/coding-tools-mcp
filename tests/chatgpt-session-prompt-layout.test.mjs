import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

test("session start prompt is available in workspace settings, collapsed by default, and keeps copy feedback", async () => {
  const settings = await readFile(new URL("../src/components/workspace/WorkspaceSettings.vue", import.meta.url), "utf8");
  const prompt = await readFile(new URL("../src/components/workspace/ChatGptSessionPrompt.vue", import.meta.url), "utf8");

  assert.match(settings, /<ChatGptSessionPrompt\s*\/>/);
  assert.match(prompt, /expanded = ref\(false\)/);
  assert.match(prompt, /View Full Prompt/);
  assert.match(prompt, /v-if="expanded"/);
  assert.match(prompt, /aria-live="polite"/);
  assert.match(prompt, /Copied/);
  assert.match(prompt, /aria-expanded="expanded"/);
});
