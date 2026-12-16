import assert from "node:assert/strict";
import test from "node:test";
import { createRenderer, nextTick, ref } from "vue";
import { loadTs } from "./helpers/load-ts.mjs";

const { statusPresentation, connectionHealthPresentation, legacySettingsSection, WORKSPACE_NAV, SETTINGS_NAV } = await loadTs("src/lib/ui-model.ts");
const { createResource } = await loadTs("src/lib/async-resource.ts");
const { mergeOwnedChanges } = await loadTs("src/lib/runtime-settings-draft.ts");
const { createWriteQueue } = await loadTs("src/lib/queued-writes.ts");
const unsaved = await loadTs("src/lib/unsaved-changes.ts");

const defer = () => {
  let resolve, reject;
  const promise = new Promise((a, b) => {
    resolve = a;
    reject = b;
  });
  return { promise, resolve, reject };
};

test("unknown status stays neutral while running, pending review, completed, and blocked map to distinct tones", () => {
  for (const status of [undefined, "unknown", "unrecognized"]) {
    assert.equal(statusPresentation(status).tone, "neutral");
  }
  assert.equal(statusPresentation("running").label, "Running");
  assert.equal(statusPresentation("awaiting_acceptance").tone, "warning");
  assert.equal(statusPresentation("completed").tone, "success");
  assert.equal(statusPresentation("blocked").tone, "danger");
});

test("legacy settings routes map to canonical panels and nav exposes five workspace and settings sections", () => {
  assert.deepEqual(legacySettingsSection("keys"), { section: "connection", panel: "keys" });
  for (const path of ["gateway", "frp"]) {
    assert.equal(legacySettingsSection(path).section, "connection");
  }
  assert.deepEqual(legacySettingsSection("software"), { section: "tools", panel: "software" });
  assert.equal(legacySettingsSection("general"), null);
  assert.equal(new Set(WORKSPACE_NAV.map((x) => x.value)).size, 5);
  assert.equal(SETTINGS_NAV.length, 5);
});

test("in-flight requests deduplicate including force refresh and separate resources stay isolated", async () => {
  const r = createResource();
  const a = createResource();
  const pending = defer();
  let calls = 0;
  const load = () => {
    calls++;
    return pending.promise;
  };
  const first = r.get(load);
  const second = r.get(load, true);
  assert.equal(first, second);
  await a.get(async () => ({ id: "workspace-B" }));
  pending.resolve({ id: "workspace-A" });
  await first;
  assert.equal(calls, 1);
  assert.equal(r.state.value.id, "workspace-A");
  assert.equal(a.state.value.id, "workspace-B");
});

test("expired cache refetches, failures keep stale data, and retries clear errors", async () => {
  let clock = 100;
  const r = createResource(50, () => {}, () => clock);
  await r.get(async () => 1);
  assert.equal(await r.get(async () => 2), 1);
  clock = 151;
  assert.equal(r.stale(), true);
  await assert.rejects(r.get(async () => { throw new Error("offline"); }));
  assert.equal(r.state.value, 1);
  assert.match(r.state.error, /offline/);
  assert.equal(r.stale(), true);
  assert.equal(await r.get(async () => 2), 2);
  assert.equal(r.state.error, null);
  assert.equal(r.stale(), false);
});

test("late responses after invalidation do not overwrite newer requests or end loading", async () => {
  const r = createResource();
  const old = defer();
  const next = defer();
  const p1 = r.get(() => old.promise);
  r.invalidate();
  const p2 = r.get(() => next.promise);
  old.resolve("old");
  await p1;
  assert.equal(r.state.value, null);
  assert.equal(r.state.loading, true);
  next.resolve("new");
  await p2;
  assert.equal(r.state.value, "new");
  assert.equal(r.state.loading, false);
});

test("old background errors do not overwrite user-updated cache state", async () => {
  const r = createResource();
  const old = defer();
  const p = r.get(() => old.promise);
  r.set({ status: "completed" });
  old.reject(new Error("old request failed"));
  await assert.rejects(p);
  assert.equal(r.state.value.status, "completed");
  assert.equal(r.state.error, null);
  assert.equal(r.state.loading, false);
});

test("saving settings merges only fields changed in the owned section", () => {
  const baseline = { auth: "bearer", restore: true, commands: "git" };
  const draft = { auth: "oauth", restore: true, commands: "old" };
  const latest = { auth: "bearer", restore: false, commands: "git,cargo" };
  assert.deepEqual(mergeOwnedChanges(latest, draft, baseline, ["auth"]), { auth: "oauth", restore: false, commands: "git,cargo" });
  assert.deepEqual(mergeOwnedChanges(latest, draft, baseline, ["restore"]), latest);
  assert.equal(latest.auth, "bearer");
});

test("workspace write queue serializes updates and recovers after a failed save", async () => {
  const queue = createWriteQueue();
  let profile = { name: "before", history: true };
  const gate = defer();
  const first = queue(async () => {
    const latest = { ...profile };
    await gate.promise;
    profile = { ...latest, name: "after" };
  });
  const second = queue(async () => {
    const latest = { ...profile };
    profile = { ...latest, history: false };
  });
  gate.resolve();
  await Promise.all([first, second]);
  assert.deepEqual(profile, { name: "after", history: false });
  await assert.rejects(queue(async () => { throw new Error("offline"); }));
  await queue(async () => {
    profile.name = "retry";
  });
  assert.equal(profile.name, "retry");
});

const renderer = createRenderer({
  createElement: () => ({}),
  createText: () => ({}),
  createComment: () => ({}),
  setText() {},
  setElementText() {},
  parentNode: () => null,
  nextSibling: () => null,
  insert() {},
  remove() {},
  patchProp() {},
});

test("unsaved changes guard supports cancel, keep on error, save and leave, discard, and unmount cleanup", async () => {
  const dirty = ref(true);
  let failure = true;
  const app = renderer.createApp({
    setup() {
      unsaved.useUnsavedChanges("Test Settings", dirty, async () => {
        if (failure) return false;
        dirty.value = false;
        return true;
      });
      return () => null;
    },
  });
  app.mount({});
  assert.equal(unsaved.hasUnsavedChanges.value, true);
  let navigation = unsaved.confirmUnsavedChanges();
  await unsaved.resolveUnsavedChanges("save");
  assert.equal(unsaved.unsavedDialogOpen.value, true);
  assert.match(unsaved.unsavedError.value, /Failed to save Test Settings/);
  assert.equal(dirty.value, true);
  await unsaved.resolveUnsavedChanges("cancel");
  assert.equal(await navigation, false);
  assert.equal(dirty.value, true);
  failure = false;
  navigation = unsaved.confirmUnsavedChanges();
  await unsaved.resolveUnsavedChanges("save");
  assert.equal(await navigation, true);
  assert.equal(dirty.value, false);
  dirty.value = true;
  await nextTick();
  navigation = unsaved.confirmUnsavedChanges();
  await unsaved.resolveUnsavedChanges("discard");
  assert.equal(await navigation, true);
  app.unmount();
  assert.equal(unsaved.hasUnsavedChanges.value, false);
});

test("disabled and unchecked connection health states stay neutral instead of healthy", () => {
  const disabled = connectionHealthPresentation({ ok: true, detail: "Public endpoint is Disabled (local-only mode)" });
  const unchecked = connectionHealthPresentation({ ok: false, detail: "Service is stopped; connection Unchecked." });
  assert.deepEqual(disabled, { status: "stopped", label: "Disabled" });
  assert.deepEqual(unchecked, { status: "unknown", label: "Unchecked" });
  assert.equal(connectionHealthPresentation({ ok: true, detail: "HTTP 200" }).label, "Healthy");
  assert.equal(connectionHealthPresentation({ ok: false, detail: "Connection timed out" }).label, "Failed");
});
