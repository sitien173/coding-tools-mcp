import assert from "node:assert/strict";
import test from "node:test";
import { createRenderer, nextTick, ref } from "vue";
import { loadTs } from "./helpers/load-ts.mjs";

const { taskFocus, planProgress, statusPresentation, connectionHealthPresentation, legacySettingsSection, WORKSPACE_NAV, SETTINGS_NAV } = await loadTs("src/lib/ui-model.ts");
const { createResource } = await loadTs("src/lib/async-resource.ts");
const { mergeOwnedChanges } = await loadTs("src/lib/runtime-settings-draft.ts");
const { createWriteQueue } = await loadTs("src/lib/queued-writes.ts");
const unsaved = await loadTs("src/lib/unsaved-changes.ts");
const { locale, setLocale } = await loadTs("src/lib/i18n.ts");

const defer = () => {
  let resolve, reject;
  const promise = new Promise((a, b) => {
    resolve = a;
    reject = b;
  });
  return { promise, resolve, reject };
};

test("计划作为当前任务标题，关联目标提供说明，执行步骤准确定位", () => {
  const prevLocale = locale.value;
  try {
    setLocale("en");
    const state = {
      focus_goal_id: "g2",
      focus_plan_id: "p",
      goals: [{ id: "g", title: "所属目标" }, { id: "g2", title: "其他目标" }],
      plans: [{ id: "p", goal_id: "g", title: "当前计划", steps: [{ id: "s", title: "正在执行", status: "in_progress" }] }],
      execution: { step_id: "s" },
    };
    const focus = taskFocus(state);
    assert.equal(focus.title, "当前计划");
    assert.equal(focus.detail, "所属目标");
    assert.equal(focus.step.id, "s");
    assert.equal(taskFocus(null).title, "No current task");

    setLocale("zh-CN");
    assert.equal(taskFocus(null).title, "暂无当前任务");
  } finally {
    setLocale(prevLocale);
  }
});

test("完成与跳过分别计数，零步骤不伪造进度", () => {
  const prevLocale = locale.value;
  try {
    setLocale("en");
    assert.deepEqual(
      planProgress({ steps: [{ status: "completed" }, { status: "skipped" }, { status: "pending" }, { status: "in_progress" }] }),
      { completed: 1, skipped: 1, total: 4, percent: 50, label: "Done 2/4 · Completed 1 · Skipped 1" },
    );
    assert.equal(planProgress(null).percent, 0);
    assert.equal(planProgress({ steps: [] }).label, "No steps defined");

    setLocale("zh-CN");
    assert.deepEqual(
      planProgress({ steps: [{ status: "completed" }, { status: "skipped" }, { status: "pending" }, { status: "in_progress" }] }),
      { completed: 1, skipped: 1, total: 4, percent: 50, label: "已处理 2/4 · 完成 1 · 跳过 1" },
    );
    assert.equal(planProgress({ steps: [] }).label, "未定义步骤");
  } finally {
    setLocale(prevLocale);
  }
});

test("未知状态保持中性，执行中与待验收和完成分别表达", () => {
  const prevLocale = locale.value;
  try {
    setLocale("en");
    for (const status of [undefined, "unknown", "unrecognized"]) {
      assert.equal(statusPresentation(status).tone, "neutral");
    }
    const enRunning = statusPresentation("running").label;
    assert.equal(enRunning, "Running");
    assert.equal(statusPresentation("awaiting_acceptance").tone, "warning");
    assert.equal(statusPresentation("completed").tone, "success");
    assert.equal(statusPresentation("blocked").tone, "danger");

    setLocale("zh-CN");
    const zhRunning = statusPresentation("running").label;
    assert.equal(zhRunning, "运行中");
    assert.notEqual(enRunning, zhRunning);
  } finally {
    setLocale(prevLocale);
  }
});

test("旧设置入口映射到唯一管理位置，导航具有完整六页与六分类", () => {
  assert.deepEqual(legacySettingsSection("keys"), { section: "connection", panel: "keys" });
  for (const path of ["gateway", "frp"]) {
    assert.equal(legacySettingsSection(path).section, "connection");
  }
  assert.deepEqual(legacySettingsSection("software"), { section: "tools", panel: "software" });
  assert.equal(legacySettingsSection("general"), null);
  assert.equal(new Set(WORKSPACE_NAV.map((x) => x.value)).size, 6);
  assert.equal(SETTINGS_NAV.length, 6);
  assert.ok(SETTINGS_NAV.some((item) => item.value === "computer"));
});

test("同一工作区请求去重，包括强制刷新；不同资源互不覆盖", async () => {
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

test("缓存过期才重新请求；失败保留旧数据且标记过期；重试清除错误", async () => {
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

test("缓存失效后的晚返回结果不能覆盖新请求，也不能结束新请求的 loading", async () => {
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

test("用户操作更新缓存后，旧后台错误不能覆盖验收成功结果", async () => {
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

test("设置保存仅更新本分类中真正修改的字段，保留其他分类的新值", () => {
  const baseline = { auth: "bearer", restore: true, commands: "git" };
  const draft = { auth: "oauth", restore: true, commands: "old" };
  const latest = { auth: "bearer", restore: false, commands: "git,cargo" };
  assert.deepEqual(mergeOwnedChanges(latest, draft, baseline, ["auth"]), { auth: "oauth", restore: false, commands: "git,cargo" });
  assert.deepEqual(mergeOwnedChanges(latest, draft, baseline, ["restore"]), latest);
  assert.equal(latest.auth, "bearer");
});

test("工作区不同保存分组串行读取最新配置，前一次失败不阻塞后续保存", async () => {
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

test("草稿保护支持取消、失败保留、保存并离开与放弃；卸载移除登记", async () => {
  const prevLocale = locale.value;
  setLocale("en");
  try {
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
  } finally {
    setLocale(prevLocale);
  }
});

test("无明确目标关联时不猜测关系，其他计划的执行步骤不作为当前步骤", () => {
  const state = {
    focus_goal_id: "other",
    focus_plan_id: "p",
    goals: [{ id: "other", title: "其他目标" }],
    plans: [{ id: "p", goal_id: null, title: "独立计划", objective: "独立工作", steps: [{ id: "shared-id", title: "未开始", status: "pending" }] }],
    execution: { plan_id: "different", step_id: "shared-id" },
  };
  const focus = taskFocus(state);
  assert.equal(focus.goal, null);
  assert.equal(focus.detail, "独立工作");
  assert.equal(focus.step, null);
});

test("公网未启用和连接未检查保持中性，不表达为连接正常", () => {
  const prevLocale = locale.value;
  try {
    setLocale("en");
    const enDisabled = connectionHealthPresentation({ ok: true, detail: "公网入口未启用（仅本地模式）" });
    const enUnchecked = connectionHealthPresentation({ ok: false, detail: "服务已停止，连接未检查。" });
    assert.deepEqual(enDisabled, { status: "stopped", label: "Disabled" });
    assert.deepEqual(enUnchecked, { status: "unknown", label: "Unchecked" });
    assert.equal(connectionHealthPresentation({ ok: true, detail: "HTTP 200" }).label, "Healthy");
    assert.equal(connectionHealthPresentation({ ok: false, detail: "连接超时" }).label, "Failed");

    setLocale("zh-CN");
    const zhDisabled = connectionHealthPresentation({ ok: true, detail: "公网入口未启用（仅本地模式）" });
    const zhUnchecked = connectionHealthPresentation({ ok: false, detail: "服务已停止，连接未检查。" });
    assert.deepEqual(zhDisabled, { status: "stopped", label: "未启用" });
    assert.deepEqual(zhUnchecked, { status: "unknown", label: "未检查" });
    assert.equal(connectionHealthPresentation({ ok: true, detail: "HTTP 200" }).label, "正常");
    assert.equal(connectionHealthPresentation({ ok: false, detail: "连接超时" }).label, "失败");
    assert.notEqual(enDisabled.label, zhDisabled.label);
    assert.notEqual(enUnchecked.label, zhUnchecked.label);
  } finally {
    setLocale(prevLocale);
  }
});
