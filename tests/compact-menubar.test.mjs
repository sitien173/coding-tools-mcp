import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

const source = async path => readFile(new URL(`../${path}`, import.meta.url), "utf8");

test("compact mode destroys the macOS WebView without stopping MCP services", async () => {
  const chrome = await source("src-tauri/src/commands/window_chrome.rs");
  const memory = await source("src-tauri/src/commands/ui_memory.rs");
  assert.match(chrome, /pub fn enter_compact_mode\(/);
  assert.match(chrome, /window\.destroy\(\)/);
  assert.match(chrome, /WebviewWindowBuilder::from_config/);
  assert.match(chrome, /SAVED_GEOMETRY/);
  assert.match(chrome, /set_activation_policy\(ActivationPolicy::Accessory\)/);
  assert.match(chrome, /set_activation_policy\(ActivationPolicy::Regular\)/);
  assert.match(memory, /window_chrome::is_compact_mode\(\)/);
  assert.match(memory, /window_chrome::is_exit_armed\(\)/);
  assert.match(chrome, /if is_compact_mode\(\)/);
  assert.doesNotMatch(chrome, /stop_runtime|stop_global_gateway|stop_tunnel/);
});

test("macOS menu reports status, memory and offers restore, refresh, quit", async () => {
  const desktop = await source("src-tauri/src/lib.rs");
  assert.match(desktop, /"Restore Main Window"/);
  assert.match(desktop, /"Refresh Memory & Service Status"/);
  assert.match(desktop, /"Quit Completely"/);
  assert.match(desktop, /"MCP Service: /);
  assert.match(desktop, /Main UI: Unloaded \(no active main WebView\)/);
  assert.match(desktop, /WebKit helper processes \(may linger\)/);
  assert.match(desktop, /"Estimated Memory: /);
  assert.match(desktop, /"Workspaces: /);
  assert.match(desktop, /show_menu_on_left_click\(cfg!\(target_os = "macos"\)\)/);
  assert.match(desktop, /Duration::from_secs\(120\)/);
});

test("tray compact request routes through unsaved changes guard", async () => {
  const desktop = await source("src-tauri/src/lib.rs");
  const app = await source("src/App.vue");
  assert.match(desktop, /app\.emit\("compact-requested"/);
  assert.match(app, /listen\("compact-requested"/);
  assert.match(app, /confirmUnsavedChanges\(\)/);
  assert.match(app, /enterCompactMode\(\)/);
  const settings = await source("src/views/settings/GeneralSettingsView.vue");
  assert.match(settings, /Compact Mode \(Close UI\)/);
});
