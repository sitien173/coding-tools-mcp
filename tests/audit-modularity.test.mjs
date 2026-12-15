import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

const source = (path) => readFile(new URL("../" + path, import.meta.url), "utf8");

test("audit console delegates data ownership to one composable and focused subcomponents", async () => {
  const page = await source("src/views/ToolAuditView.vue");
  const store = await source("src/lib/audit/use-tool-audit.ts");
  assert.match(page, /useToolAudit\(\)/);
  assert.match(page, /<AuditFilterBar/);
  assert.match(page, /<AuditOverviewAndRetention/);
  assert.match(store, /export function useToolAudit\(\)/);
  assert.match(store, /listToolAuditRecords\(buildFilter\(nextOffset\)\)/);
  assert.match(store, /sequence !== loadSequence/);
  assert.match(store, /await clearToolAuditRecords/);
  assert.doesNotMatch(page, /listToolAuditRecords\(/);
});

test("Gateway settings view delegates cards to focused modules", async () => {
  const gatewayView = await source("src/views/settings/GatewaySettingsView.vue");
  assert.match(gatewayView, /<GatewayTunnelConfigCard/);
  assert.match(gatewayView, /<GatewayHealthCard/);
  assert.match(gatewayView, /<GeminiAppConnector/);
});

test("Global MCP routing isolates scope resolution from tool dispatch", async () => {
  const server = await source("src-tauri/src/mcp/server.rs");
  const dispatch = await source("src-tauri/src/mcp/server/dispatch.rs");
  const scope = await source("src-tauri/src/mcp/server/scope.rs");
  assert.match(server, /pub use dispatch::handle_gateway_request;/);
  assert.match(server, /pub use scope::audit_workspace_hint;/);
  assert.match(dispatch, /fn handle_gateway_tools_call\(/);
  assert.match(dispatch, /fn handle_workspace_tool\(/);
  assert.match(dispatch, /attach_review_session\(&request, &structured/);
  assert.match(scope, /fn remove_workspace_scope\(/);
  assert.match(scope, /INVALID_WORKSPACE_SCOPE/);
  assert.match(scope, /WORKSPACE_NOT_SELECTED/);
});

test("audit rows use typed output events rather than mutating parent filters", async () => {
  const page = await source("src/views/ToolAuditView.vue");
  const row = await source("src/components/audit/AuditRecordRow.vue");
  assert.match(page, /<AuditRecordRow/);
  assert.match(page, /@filter-session="quickFilterBySession"/);
  assert.match(row, /defineEmits</);
  assert.match(row, /"copy-text": \[text: string, key: string, label: string\]/);
  assert.match(row, /emit\('toggle'\)/);
  assert.doesNotMatch(row, /listToolAuditRecords|clearToolAuditRecords/);
});

test("workspace commands keep stable exports but split independent domains", async () => {
  const root = await source("src-tauri/src/commands/workspace.rs");
  assert.match(root, /mod crud;/);
  assert.match(root, /mod git;/);
  assert.match(root, /mod ide;/);
  assert.match(root, /mod reviews;/);
  assert.match(await source("src-tauri/src/commands/workspace/git.rs"), /pub async fn get_workspace_git_summary/);
  assert.match(await source("src-tauri/src/commands/workspace/crud.rs"), /pub async fn delete_workspace/);
  assert.match(await source("src-tauri/src/commands/workspace/reviews.rs"), /pub async fn list_workspace_reviews/);
});

test("stdio bridge, review, tool audit, and tool dispatch separate core domains from orchestration", async () => {
  const bridge = await source("src-tauri/src/mcp/stdio_bridge.rs");
  assert.match(bridge, /mod auth;/);
  assert.match(bridge, /mod compact;/);
  assert.match(bridge, /mod transport;/);

  const review = await source("src-tauri/src/review.rs");
  assert.match(review, /mod diff;/);
  assert.match(review, /mod git_scan;/);
  assert.match(review, /mod store;/);
  assert.match(review, /pub use diff::snapshot_text_files;/);

  const audit = await source("src-tauri/src/tool_audit.rs");
  assert.match(audit, /mod sanitize;/);
  assert.match(audit, /mod store;/);

  const dispatch = await source("src-tauri/src/tools/dispatch.rs");
  assert.match(dispatch, /mod cwd;/);
  assert.match(dispatch, /mod gates;/);
  assert.match(dispatch, /mod ledger;/);
  assert.match(dispatch, /mod routing;/);
});
