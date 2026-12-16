# English-Only Repository Plan

**Design:** [DESIGN.md](DESIGN.md)
**Context key:** `english-only`
**Base:** `refs/plans/english-only/base` (`d4a1929e6169bfe2ab491dffc630635ef4ace4e3`)
**Commit:** `refactor!: remove Chinese text and UI i18n, use English only`

## Outcome & Scope

The repository has no Chinese text in tracked files. The UI has no i18n layer and shows English text inline. README.md holds the English README. Behavior does not change other than the language of text, the removed language setting, and the English history headings.

Out of scope: ignored paths, user data on disk, and `docs/plans/`.

**Common rules for every phase:** Follow the translation rules in DESIGN.md. Change only the language of text, except for the i18n removal in Phases 1 to 3. Do not change identifiers, JSON keys, CLI flags, or error codes. If a test outside this file list asserts a string that this phase translates, update only that assertion and report the file in FILES MODIFIED. Before you edit or delete a function, run `node .gitnexus/run.cjs impact <symbol> --direction upstream --repo .` and report HIGH or CRITICAL risk.

## Baseline Evidence

- `pnpm run verify`: not run to completion by the Coordinator. The user confirmed on 2026-12-16 that the baseline at `d4a1929` is green. The Coordinator stopped its own run on the user's request.
- `rg -l --hidden -g '!.git' -g '!docs/plans' '[\p{Han}]' .`: 147 paths with 3301 matching lines at base.

### Phase 1: Inline English in src/lib, App.vue, and shared components

**Phase Request:** Replace each `t()` call in the listed files with the exact English string from `src/locales/en.ts`. Use a template literal where the key has `{name}` placeholders. Remove the `t` import where no call stays. Translate any other Chinese text in these files.
**Goal:** No listed file imports from `src/lib/i18n.ts` or contains Chinese text.
**Depends on:** none
**Invariants & Boundaries:** `src/lib/i18n.ts` and `src/locales/*` stay in place in this phase. Views and `src/components/settings`, `src/components/workspace` are out of scope.
**Files:**
- Modify: `src/App.vue`
- Modify: `src/components/AppShell.vue`
- Modify: `src/components/CloseConfirmDialog.vue`
- Modify: `src/components/GlobalSearchDialog.vue`
- Modify: `src/components/SecretField.vue`
- Modify: `src/components/ThemeToggle.vue`
- Modify: `src/components/ToastHost.vue`
- Modify: `src/components/UnsavedChangesDialog.vue`
- Modify: `src/components/WorkspaceNavItem.vue`
- Modify: `src/components/audit/AuditFilterBar.vue`
- Modify: `src/components/audit/AuditOverviewAndRetention.vue`
- Modify: `src/components/audit/AuditRecordRow.vue`
- Modify: `src/components/dashboard/DashboardPreferencesPopover.vue`
- Modify: `src/components/dashboard/DashboardUsagePane.vue`
- Modify: `src/components/dashboard/DashboardWorkspacesPane.vue`
- Modify: `src/components/dashboard/QuickStartGuide.vue`
- Modify: `src/components/dashboard/WelcomeGuide.vue`
- Modify: `src/components/dashboard/WorkspaceRowMenu.vue`
- Modify: `src/components/ui/ConfirmDialog.vue`
- Modify: `src/components/ui/ModalDialog.vue`
- Modify: `src/components/ui/SaveBar.vue`
- Modify: `src/components/ui/SegmentedControl.vue`
- Modify: `src/lib/agent-context.ts`
- Modify: `src/lib/audit/use-tool-audit.ts`
- Modify: `src/lib/composables/use-clipboard.ts`
- Modify: `src/lib/formatters.ts`
- Modify: `src/lib/gemini-connector.ts`
- Modify: `src/lib/global-search.ts`
- Modify: `src/lib/palette.ts`
- Modify: `src/lib/settings/use-gateway-settings.ts`
- Modify: `src/lib/stores/health.ts`
- Modify: `src/lib/ui-model.ts`
- Modify: `src/lib/unsaved-changes.ts`
- Modify: `src/lib/upstream-mcp/upstream-draft.ts`
- Modify: `src/lib/upstream-mcp/use-upstream-mcp.ts`
**Interfaces:**
- Uses: `src/lib/i18n.ts`: `export function t(key: MessageKey, params?: Record<string, string | number>): string`, removed from these call sites.
**Tasks:**
1. Inline English text in the `src/lib` files.
2. Inline English text in `src/App.vue` and the `src/components` files of this phase.
3. Update test assertions that the inlining breaks.
**Acceptance Criteria:**
- `rg -n 'lib/i18n|\bt\(' <phase files>` finds no `t()` call from i18n and no i18n import.
- `rg -n '[\p{Han}]' <phase files>` prints nothing.
**Reviewer Checklist:**
- Each inlined string equals the `en.ts` value for its key.
- Placeholder substitution keeps the same values.
- No local variable named `t` was removed by mistake.
**Worker Checks:**
- `pnpm run check && pnpm run lint && pnpm run test:ui`
**Verification Checks:**
- `pnpm run verify`

### Phase 2: Inline English in settings and workspace components

**Phase Request:** Same as the Phase 1 request, for the files below.
**Goal:** No listed file imports from `src/lib/i18n.ts` or contains Chinese text.
**Depends on:** Phase 1
**Invariants & Boundaries:** `src/lib/i18n.ts` and `src/locales/*` stay in place. Views are out of scope.
**Files:**
- Modify: `src/components/settings/AgentContextPicker.vue`
- Modify: `src/components/settings/GatewayHealthCard.vue`
- Modify: `src/components/settings/GatewayTunnelConfigCard.vue`
- Modify: `src/components/settings/GeminiAppConnector.vue`
- Modify: `src/components/settings/GeneralContextCard.vue`
- Modify: `src/components/settings/GeneralPermissionsCard.vue`
- Modify: `src/components/settings/GeneralProxyCard.vue`
- Modify: `src/components/settings/HighRiskGrantCard.vue`
- Modify: `src/components/settings/KeyValueSecretEditor.vue`
- Modify: `src/components/settings/LocalClientSetup.vue`
- Modify: `src/components/settings/PalettePicker.vue`
- Modify: `src/components/settings/PortTunnelCard.vue`
- Modify: `src/components/settings/UpstreamImportModal.vue`
- Modify: `src/components/settings/UpstreamServerEditorModal.vue`
- Modify: `src/components/settings/UpstreamServerListCard.vue`
- Modify: `src/components/settings/UpstreamTakeoverBackupsCard.vue`
- Modify: `src/components/settings/UpstreamToolsModal.vue`
- Modify: `src/components/workspace/ChatGptSessionPrompt.vue`
- Modify: `src/components/workspace/HistoryContextPanel.vue`
- Modify: `src/components/workspace/RuntimePolicyPanel.vue`
- Modify: `src/components/workspace/WorkspaceChanges.vue`
- Modify: `src/components/workspace/WorkspaceConfiguration.vue`
- Modify: `src/components/workspace/WorkspaceDiagnostics.vue`
- Modify: `src/components/workspace/WorkspaceHeader.vue`
- Modify: `src/components/workspace/WorkspaceOverview.vue`
- Modify: `src/components/workspace/WorkspaceSettings.vue`
**Interfaces:**
- Uses: `src/lib/i18n.ts`: `export function t(key: MessageKey, params?: Record<string, string | number>): string`, removed from these call sites.
**Tasks:**
1. Inline English text in `src/components/settings`.
2. Inline English text in `src/components/workspace`.
3. Update test assertions that the inlining breaks, including Rust tests that read `ChatGptSessionPrompt.vue`.
**Acceptance Criteria:**
- No phase file imports `lib/i18n`.
- `rg -n '[\p{Han}]' <phase files>` prints nothing.
**Reviewer Checklist:**
- Each inlined string equals the `en.ts` value for its key.
- `src-tauri/src/mcp/server/tests.rs` assertions on `ChatGptSessionPrompt.vue` still pass.
**Worker Checks:**
- `pnpm run check && pnpm run lint && pnpm run test:ui && cargo test --manifest-path src-tauri/Cargo.toml --lib --locked mcp::server`
**Verification Checks:**
- `pnpm run verify`

### Phase 3: Inline English in views and delete the i18n layer

**Phase Request:** Inline English text in every view. Delete the i18n module, both locale files, the language setting, and the i18n test. Translate Chinese test data and fixtures to English.
**Goal:** The UI has no i18n code and no Chinese text. UI tests have no Chinese text.
**Depends on:** Phase 2
**Invariants & Boundaries:** No other settings change. `document.documentElement.lang` is `en` through `index.html`.
**Files:**
- Modify: `index.html`
- Modify: `src/views/ComponentGalleryView.vue`
- Modify: `src/views/DashboardView.vue`
- Modify: `src/views/ToolAuditView.vue`
- Modify: `src/views/WorkspaceView.vue`
- Modify: `src/views/settings/FrpSettingsView.vue`
- Modify: `src/views/settings/GatewaySettingsView.vue`
- Modify: `src/views/settings/GeneralSettingsView.vue`
- Modify: `src/views/settings/KeysSettingsView.vue`
- Modify: `src/views/settings/SettingsView.vue`
- Modify: `src/views/settings/SoftwareSettingsView.vue`
- Modify: `src/views/settings/UpstreamMcpSettingsView.vue`
- Modify: `tests/agent-context-picker-and-autostart.test.mjs`
- Modify: `tests/chatgpt-session-prompt-layout.test.mjs`
- Modify: `tests/compact-menubar.test.mjs`
- Modify: `tests/fixtures/ui-fixture.js`
- Modify: `tests/fixtures/ui.html`
- Modify: `tests/formatters-and-validators.test.mjs`
- Modify: `tests/gemini-app-connector.test.mjs`
- Modify: `tests/global-search-and-subnav.test.mjs`
- Modify: `tests/ui-model.test.mjs`
- Modify: `tests/upstream-mcp-settings.test.mjs`
- Modify: `src/lib/formatters.ts` if a locale branch stays
- Delete: `src/lib/i18n.ts`
- Delete: `src/locales/en.ts`
- Delete: `src/locales/zh-CN.ts`
- Delete: `tests/i18n.test.mjs`
**Interfaces:**
- Removes: `src/lib/i18n.ts`: `t`, `locale`, `setLocale`, `type Locale`.
**Tasks:**
1. Inline English text in `src/views` and remove the language control and `LOCALE_OPTIONS` from `GeneralSettingsView.vue`.
2. Delete the i18n module, the locale files, and `tests/i18n.test.mjs`.
3. Rewrite tests that load `i18n.ts` or the locale files to assert English text. Translate fixtures and `index.html`.
**Acceptance Criteria:**
- `rg -n 'i18n|locales/' src tests` prints no import or load of the deleted files.
- `rg -n '[\p{Han}]' src tests index.html` prints nothing.
- `pnpm run check:dead` reports no unused export.
**Reviewer Checklist:**
- No removed test covered behavior other than locale switching.
- The language setting is gone from the settings UI and from global search.
**Worker Checks:**
- `pnpm run check:fe`
**Verification Checks:**
- `pnpm run verify`

### Phase 4: Translate Rust app shell, CLI, commands, and platform code

**Phase Request:** Translate all Chinese text in the listed Rust files and `Info.plist`: user-facing strings, errors, log messages, tray menu text, CLI output, comments, and doc comments. Replace Chinese test data with ASCII English and fix the assertions.
**Goal:** No Chinese text in the listed files.
**Depends on:** Phase 3
**Invariants & Boundaries:** Menu IDs, command names, serde names, and CLI flags stay unchanged.
**Files:**
- Modify: `src-tauri/Info.plist`
- Modify: `src-tauri/src/agent_context.rs`
- Modify: `src-tauri/src/agent_context/presentation.rs`
- Modify: `src-tauri/src/auth/oauth_flow/handlers.rs`
- Modify: `src-tauri/src/cli.rs`
- Modify: `src-tauri/src/cli/config_cmd.rs`
- Modify: `src-tauri/src/cli/daemon.rs`
- Modify: `src-tauri/src/cli/systemd_cmd.rs`
- Modify: `src-tauri/src/cli/upstream_cmd.rs`
- Modify: `src-tauri/src/cli/workspace_cmd.rs`
- Modify: `src-tauri/src/commands/agent_context.rs`
- Modify: `src-tauri/src/commands/app_info.rs`
- Modify: `src-tauri/src/commands/frp_profiles.rs`
- Modify: `src-tauri/src/commands/global_gateway.rs`
- Modify: `src-tauri/src/commands/history.rs`
- Modify: `src-tauri/src/commands/logs.rs`
- Modify: `src-tauri/src/commands/runtime.rs`
- Modify: `src-tauri/src/commands/runtime_settings.rs`
- Modify: `src-tauri/src/commands/secrets.rs`
- Modify: `src-tauri/src/commands/software.rs`
- Modify: `src-tauri/src/commands/tool_audit.rs`
- Modify: `src-tauri/src/commands/ui_memory.rs`
- Modify: `src-tauri/src/commands/upstream_mcp.rs`
- Modify: `src-tauri/src/commands/window_chrome.rs`
- Modify: `src-tauri/src/commands/workspace/crud.rs`
- Modify: `src-tauri/src/commands/workspace/git.rs`
- Modify: `src-tauri/src/commands/workspace/ide.rs`
- Modify: `src-tauri/src/commands/workspace/reviews.rs`
- Modify: `src-tauri/src/commands/workspace/terminal.rs`
- Modify: `src-tauri/src/data/migrate.rs`
- Modify: `src-tauri/src/global_gateway.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/platform/autostart.rs`
- Modify: `src-tauri/src/platform/local_ipc.rs`
- Modify: `src-tauri/src/platform/macos/process.rs`
- Modify: `src-tauri/src/platform/mod.rs`
- Modify: `src-tauri/src/platform/open.rs`
- Modify: `src-tauri/src/platform/single_instance.rs`
- Modify: `src-tauri/src/platform/windows/process.rs`
- Modify: `src-tauri/src/runtime/port.rs`
- Modify: `src-tauri/src/runtime/service.rs`
- Modify: `src-tauri/src/runtime/supervisor.rs`
- Modify: `src-tauri/src/settings/model.rs`
- Modify: `src-tauri/src/update/mod.rs`
- Modify: `src-tauri/src/util/http.rs`
- Modify: `src-tauri/src/util/text.rs`
- Modify: `src-tauri/src/workspace/auto_discover.rs`
- Modify: `src-tauri/src/workspace/model.rs`
**Tasks:**
1. Translate `lib.rs`, `cli*`, and `commands/**`.
2. Translate `platform/**`, `runtime/**`, `settings`, `update`, `data`, `util`, `auth`, `workspace`, `agent_context*`, `global_gateway.rs`, and `Info.plist`.
3. Update JS tests in `tests/` and Rust tests that assert the translated strings.
**Acceptance Criteria:**
- `rg -n '[\p{Han}]' <phase files>` prints nothing.
- `src-tauri/src/util/text.rs` tests use ASCII data and still pass.
**Reviewer Checklist:**
- No format placeholder changed in count or order.
- `Info.plist` stays valid XML and `src-tauri/tests/macos_info_plist.rs` passes.
**Worker Checks:**
- `pnpm run check:rust:fmt && pnpm run check:rust:clippy && pnpm run check:rust:test && pnpm run test:ui`
**Verification Checks:**
- `pnpm run verify`

### Phase 5: Translate Rust tools, MCP, tunnel, upstream MCP, and Rust tests

**Phase Request:** Same as the Phase 4 request, for the files below. In `src-tauri/src/tools/history/markdown.rs`, use English headings only, per DESIGN.md.
**Goal:** No Chinese text in `src-tauri`.
**Depends on:** Phase 4
**Invariants & Boundaries:** MCP tool names, schemas, and JSON keys stay unchanged. No legacy Chinese heading support.
**Files:**
- Modify: `src-tauri/src/harness/state.rs`
- Modify: `src-tauri/src/harness/tools.rs`
- Modify: `src-tauri/src/mcp/gateway_state.rs`
- Modify: `src-tauri/src/mcp/gateway_state/registry.rs`
- Modify: `src-tauri/src/mcp/listener.rs`
- Modify: `src-tauri/src/mcp/listener/tests.rs`
- Modify: `src-tauri/src/mcp/server.rs`
- Modify: `src-tauri/src/mcp/server/dispatch.rs`
- Modify: `src-tauri/src/mcp/server/scope.rs`
- Modify: `src-tauri/src/mcp/server/tests.rs`
- Modify: `src-tauri/src/tool_audit.rs`
- Modify: `src-tauri/src/tool_audit/store.rs`
- Modify: `src-tauri/src/tool_audit/tests.rs`
- Modify: `src-tauri/src/tools/context.rs`
- Modify: `src-tauri/src/tools/dispatch.rs`
- Modify: `src-tauri/src/tools/dispatch/cwd.rs`
- Modify: `src-tauri/src/tools/dispatch/gates.rs`
- Modify: `src-tauri/src/tools/dispatch/ledger.rs`
- Modify: `src-tauri/src/tools/exec.rs`
- Modify: `src-tauri/src/tools/exec/diagnostics.rs`
- Modify: `src-tauri/src/tools/exec/request.rs`
- Modify: `src-tauri/src/tools/exec/resolver.rs`
- Modify: `src-tauri/src/tools/exec/runner.rs`
- Modify: `src-tauri/src/tools/git.rs`
- Modify: `src-tauri/src/tools/history/context.rs`
- Modify: `src-tauri/src/tools/history/lifecycle.rs`
- Modify: `src-tauri/src/tools/history/markdown.rs`
- Modify: `src-tauri/src/tools/history/mod.rs`
- Modify: `src-tauri/src/tools/history/storage.rs`
- Modify: `src-tauri/src/tools/history/validation.rs`
- Modify: `src-tauri/src/tools/mod.rs`
- Modify: `src-tauri/src/tools/patch.rs`
- Modify: `src-tauri/src/tools/policy.rs`
- Modify: `src-tauri/src/tools/risk_grant.rs`
- Modify: `src-tauri/src/tools/session/process.rs`
- Modify: `src-tauri/src/tools/tool_output.rs`
- Modify: `src-tauri/src/tools/workspace.rs`
- Modify: `src-tauri/src/tunnel/cloudflare.rs`
- Modify: `src-tauri/src/tunnel/download.rs`
- Modify: `src-tauri/src/tunnel/frp/client/health.rs`
- Modify: `src-tauri/src/tunnel/frp/client/install.rs`
- Modify: `src-tauri/src/tunnel/frp/client/managed.rs`
- Modify: `src-tauri/src/tunnel/frp/client/runtime.rs`
- Modify: `src-tauri/src/tunnel/helpers.rs`
- Modify: `src-tauri/src/tunnel/process.rs`
- Modify: `src-tauri/src/tunnel/software.rs`
- Modify: `src-tauri/src/upstream_mcp/client.rs`
- Modify: `src-tauri/src/upstream_mcp/import/json.rs`
- Modify: `src-tauri/src/upstream_mcp/manager/mod.rs`
- Modify: `src-tauri/src/upstream_mcp/manager/pool.rs`
- Modify: `src-tauri/src/upstream_mcp/manager/proxy.rs`
- Modify: `src-tauri/src/upstream_mcp/model.rs`
- Modify: `src-tauri/src/upstream_mcp/naming.rs`
- Modify: `src-tauri/src/upstream_mcp/takeover.rs`
- Modify: `src-tauri/src/upstream_mcp/transport_http.rs`
- Modify: `src-tauri/src/upstream_mcp/transport_sse.rs`
- Modify: `src-tauri/src/upstream_mcp/transport_stdio.rs`
- Modify: `src-tauri/tests/call_tool_contract.rs`
- Modify: `src-tauri/tests/call_tool_security.rs`
- Modify: `src-tauri/tests/harness_tool_contract.rs`
- Modify: `src-tauri/tests/history_session.rs`
**Tasks:**
1. Translate `tools/**`, including history headings.
2. Translate `mcp/**`, `harness/**`, `tool_audit*`, `tunnel/**`, `upstream_mcp/**`.
3. Translate `src-tauri/tests/*.rs` and fix the assertions.
**Acceptance Criteria:**
- `rg -n '[\p{Han}]' src-tauri` prints nothing.
**Reviewer Checklist:**
- History headings are written and read with the same English constants.
- UTF-8 truncation tests still test a cut at the budget boundary.
**Worker Checks:**
- `pnpm run check:rust:fmt && pnpm run check:rust:clippy && pnpm run check:rust:test && pnpm run test:ui`
**Verification Checks:**
- `pnpm run verify`

### Phase 6: Translate docs, scripts, CI, and agent files; move README

**Phase Request:** Translate all Chinese text in the listed files. Replace `README.md` content with `README.en.md` content, remove the language links, delete `README.en.md`, and update every link to `README.en.md`.
**Goal:** `rg -l --hidden -g '!.git' -g '!docs/plans' '[\p{Han}]' .` prints nothing.
**Depends on:** Phase 5
**Invariants & Boundaries:** CI job names, step IDs, script logic, and shell behavior stay unchanged.
**Files:**
- Modify: `.cursor/skills/goal/SKILL.md`
- Modify: `.github/workflows/ci.yml`
- Modify: `.github/workflows/macos-release.yml`
- Modify: `.github/workflows/release.yml`
- Modify: `.gitignore`
- Modify: `AGENTS.md`
- Modify: `README.md`
- Modify: `docs/design-system.json`
- Modify: `docs/design-system.md`
- Modify: `docs/graph-insights/latest.md`
- Modify: `docs/harness-connectors.md`
- Modify: `docs/linux-headless.md`
- Modify: `docs/port-tunnel.md`
- Modify: `docs/project-context.md`
- Modify: `docs/project-context/architecture.md`
- Modify: `docs/project-context/how-to-develop.md`
- Modify: `docs/project-context/how-to-test.md`
- Modify: `docs/project-context/tech-stack.md`
- Modify: `docs/ui/page-structure.json`
- Modify: `docs/web-chat-connectors.md`
- Modify: `scripts/check-version.mjs`
- Modify: `scripts/install-linux.sh`
- Modify: `scripts/sync-version.mjs`
- Delete: `README.en.md`
- Modify: every file that links to `README.en.md`
**Tasks:**
1. Move the English README and fix links.
2. Translate `docs/**`, `AGENTS.md`, `.cursor`, `.github`, `.gitignore`.
3. Translate `scripts/*` output and comments.
**Acceptance Criteria:**
- `rg -l --hidden -g '!.git' -g '!docs/plans' '[\p{Han}]' .` prints nothing.
- `rg -n 'README.en.md' .` prints nothing outside `docs/plans/`.
**Reviewer Checklist:**
- `scripts/install-linux.sh` logic is unchanged and `bash -n` passes.
- Workflow YAML stays valid.
**Worker Checks:**
- `bash -n scripts/install-linux.sh && pnpm run version:check && pnpm run test:ui`
**Verification Checks:**
- `pnpm run verify`
- `rg -l --hidden -g '!.git' -g '!docs/plans' '[\p{Han}]' .` prints nothing
