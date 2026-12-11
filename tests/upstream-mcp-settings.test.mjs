import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { loadTs } from "./helpers/load-ts.mjs";

const source = (path) => readFile(new URL("../" + path, import.meta.url), "utf8");

test("Upstream MCP hub follows modular facade architecture across Rust, CLI, and Vue", async () => {
  const facade = await source("src-tauri/src/upstream_mcp.rs");
  assert.match(facade, /mod client;/);
  assert.match(facade, /pub mod import;/);
  assert.match(facade, /mod manager;/);
  assert.match(facade, /mod model;/);
  assert.match(facade, /pub mod naming;/);
  assert.match(facade, /pub mod proxy_tools;/);
  assert.match(facade, /pub mod takeover;/);
  assert.match(facade, /mod transport_http;/);
  assert.match(facade, /mod transport_sse;/);
  assert.match(facade, /mod transport_stdio;/);

  const view = await source("src/views/settings/UpstreamMcpSettingsView.vue");
  const composable = await source("src/lib/upstream-mcp/use-upstream-mcp.ts");
  const listCard = await source("src/components/settings/UpstreamServerListCard.vue");
  const editorModal = await source("src/components/settings/UpstreamServerEditorModal.vue");
  const importModal = await source("src/components/settings/UpstreamImportModal.vue");
  const toolsModal = await source("src/components/settings/UpstreamToolsModal.vue");
  const backupsCard = await source("src/components/settings/UpstreamTakeoverBackupsCard.vue");

  assert.match(view, /useUpstreamMcp\(\)/);
  assert.match(view, /<UpstreamServerListCard/);
  assert.match(view, /<UpstreamServerEditorModal/);
  assert.match(view, /<UpstreamImportModal/);
  assert.match(view, /<UpstreamToolsModal/);
  assert.match(view, /<UpstreamTakeoverBackupsCard/);
  assert.doesNotMatch(view, /invoke\(|saveUpstreamMcpServer\(/);
  assert.match(composable, /export function useUpstreamMcp\(\)/);
  assert.match(importModal, /t\(['"]upstream\.import\.replaceToggleLabel['"]\)/);
  const { en } = await loadTs("src/locales/en.ts");
  const { zhCN } = await loadTs("src/locales/zh-CN.ts");
  assert.match(en["upstream.import.replaceToggleLabel"], /Aggregate & replace/i);
  assert.match(zhCN["upstream.import.replaceToggleLabel"], /聚合并替换原客户端配置/);

  // Pure presentation subcomponents must never call Tauri IPC directly.
  for (const child of [listCard, editorModal, importModal, toolsModal, backupsCard]) {
    assert.doesNotMatch(child, /@tauri-apps\/api|invoke\(/);
  }
});

test("Upstream MCP security guards: anti-loop header, audit unwrapping, and headless IPC reload", async () => {
  const listener = await source("src-tauri/src/mcp/listener.rs");
  const toolAudit = await source("src-tauri/src/tool_audit.rs");
  const auditRow = await source("src/components/audit/AuditRecordRow.vue");
  const localIpc = await source("src-tauri/src/platform/local_ipc.rs");
  const cli = await source("src-tauri/src/cli.rs");

  assert.match(listener, /UPSTREAM_ORIGIN_HEADER/);
  assert.match(listener, /UPSTREAM_SELF_LOOP_BLOCKED/);
  assert.match(listener, /handle_gateway_upstream_tool_call_async/);
  assert.match(listener, /notifications\/tools\/list_changed/);
  assert.match(toolAudit, /TOOL_UPSTREAM_CALL/);
  assert.match(toolAudit, /extract_proxy_facade_alias/);
  assert.match(auditRow, /record\.executionHost\.startsWith\('upstream:'\)/);
  assert.match(auditRow, /t\(["']audit\.row\.upstreamBadge["']/);
  const { en } = await loadTs("src/locales/en.ts");
  const { zhCN } = await loadTs("src/locales/zh-CN.ts");
  assert.match(en["audit.row.upstreamBadge"], /Upstream MCP →/);
  assert.match(zhCN["audit.row.upstreamBadge"], /上游 MCP →/);
  assert.match(localIpc, /ReloadUpstream/);
  assert.match(cli, /"upstream"/);
});

test("buildSavePayloadFromDraft isolates secret env/headers and respects bearer token clearing", async () => {
  const mod = await loadTs("src/lib/upstream-mcp/upstream-draft.ts");
  const { locale, setLocale } = await loadTs("src/lib/i18n.ts");

  const stdioDraft = mod.createEmptyUpstreamDraft();
  stdioDraft.alias = "github";
  stdioDraft.name = "GitHub";
  stdioDraft.transportType = "stdio";
  stdioDraft.command = "npx";
  stdioDraft.argsText = "-y\n@modelcontextprotocol/server-github\n";
  stdioDraft.originalSecretEnvKeys = ["OLD_KEY", "KEEP_KEY"];
  stdioDraft.pinnedDirectTools = ["github_search_code"];
  stdioDraft.envRows = [
    { key: "LOG_LEVEL", value: "info", secret: false },
    { key: "KEEP_KEY", value: "", secret: true, hasStoredSecret: true },
    { key: "NEW_TOKEN", value: "ghp_123", secret: true },
  ];

  const stdioOut = mod.buildSavePayloadFromDraft(stdioDraft);
  assert.deepEqual(stdioOut.server.transport.args, ["-y", "@modelcontextprotocol/server-github"]);
  assert.deepEqual(stdioOut.server.transport.env, { LOG_LEVEL: "info" });
  assert.deepEqual(stdioOut.server.transport.secretEnvKeys.sort(), ["KEEP_KEY", "NEW_TOKEN"]);
  assert.deepEqual(stdioOut.server.pinnedDirectTools, ["github_search_code"]);
  assert.deepEqual(stdioOut.secretPatch.setEnvSecrets, { NEW_TOKEN: "ghp_123" });
  assert.deepEqual(stdioOut.secretPatch.removeEnvSecrets, ["OLD_KEY"]);

  const roundTrip = mod.buildUpstreamDraftFromConfig(stdioOut.server);
  assert.equal(roundTrip.transportType, "stdio");
  assert.equal(roundTrip.command, "npx");
  assert.deepEqual(roundTrip.pinnedDirectTools, ["github_search_code"]);
  assert.deepEqual(mod.splitArgsText(roundTrip.argsText), ["-y", "@modelcontextprotocol/server-github"]);

  const httpDraft = mod.createEmptyUpstreamDraft();
  httpDraft.alias = "docs";
  httpDraft.transportType = "streamable_http";
  httpDraft.url = "https://docs.example.com/mcp";
  httpDraft.hasStoredBearer = true;
  httpDraft.clearBearerToken = true;
  const httpOut = mod.buildSavePayloadFromDraft(httpDraft);
  assert.equal(httpOut.secretPatch.bearerToken, null);
  assert.equal(httpOut.server.transport.hasBearerToken, false);

  assert.equal(mod.transportLabel("streamable_http"), "Streamable HTTP");
  const prevLocale = locale.value;
  try {
    setLocale("en");
    assert.deepEqual(mod.upstreamStatusForPill("connected"), { status: "running", label: "Connected" });
    assert.deepEqual(mod.upstreamStatusForPill("disabled"), { status: "stopped", label: "Disabled" });
    setLocale("zh-CN");
    assert.deepEqual(mod.upstreamStatusForPill("connected"), { status: "running", label: "已连接" });
    assert.deepEqual(mod.upstreamStatusForPill("disabled"), { status: "stopped", label: "已停用" });
  } finally {
    setLocale(prevLocale);
  }
});
