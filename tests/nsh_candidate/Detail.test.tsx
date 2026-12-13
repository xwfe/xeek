import { expect, open, test } from "nsh/test";

async function login(security = false) {
  const app = await open(security ? "./SecurityApp.tsx" : "./App.tsx");
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  return app;
}

test("详情逐字段读取，密码显隐、复制与返回", async () => {
  const app = await login();
  await app.type("id:search", "登录 Login");
  await app.press("id:search-submit");
  await app.waitFor("text:摘要已加载");
  await app.press("id:summary-row-0");
  expect(app.shows("id:entry-detail")).toBe(true);
  expect(app.shows("id:summary-list")).toBe(false);
  expect(app.texts()).not.toContain("synthetic-user");
  expect(app.texts().filter(text => text === "尚未读取").length).toBe(4);
  expect(app.shows("id:detail-copy")).toBe(false);
  await app.press("id:detail-read-UserName");
  await app.waitFor("text:synthetic-user");
  expect(app.texts()).toContain("synthetic-user");
  expect(app.shows("id:detail-read-UserName")).toBe(false);
  expect(app.shows("id:detail-unavailable-UserName")).toBe(true);
  await app.press("id:detail-read-URL");
  await app.waitUntil(() => !app.shows("id:detail-read-URL"));
  await app.waitFor("id:detail-unavailable-URL");
  expect(app.texts()).toContain("复制 · 未接入　打开 · 未接入");
  await app.press("id:detail-read-Notes");
  await app.waitFor("id:detail-unavailable-Notes");
  expect(app.shows("id:detail-read-Notes")).toBe(false);
  await app.press("id:detail-read-Password");
  await app.waitFor("id:detail-copy");
  expect(app.texts()).toContain("隐藏");
  expect(app.texts()).not.toContain("尚未读取");
  await app.press("id:detail-copy");
  await app.waitFor("text:已复制");
  await app.press("id:detail-read-Password");
  expect(app.texts()).toContain("尚未读取");
  expect(app.texts()).not.toContain("隐藏");
  expect(app.shows("id:detail-copy")).toBe(false);
  expect(app.texts()).not.toContain("网站已读取");
  expect(app.shows("id:detail-message")).toBe(false);
  await app.press("id:detail-back");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.shows("id:summary-row-0")).toBe(true);
});

test("详情锁库清空，重新打开不恢复已读值", async () => {
  const app = await login();
  await app.type("id:search", "登录 Login");
  await app.press("id:search-submit");
  await app.waitFor("text:摘要已加载");
  await app.press("id:summary-row-0");
  await app.press("id:detail-read-UserName");
  await app.waitFor("text:synthetic-user");
  await app.press("id:detail-read-Password");
  await app.waitFor("id:detail-copy");
  await app.press("id:detail-lock");
  await app.waitFor("text:已锁库");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.texts()).not.toContain("synthetic-user");
  expect(app.texts()).not.toContain("隐藏");
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  await app.press("id:summary-row-0");
  expect(app.texts()).not.toContain("synthetic-user");
  expect(app.texts().filter(text => text === "尚未读取").length).toBe(4);
});

async function staleReply(revoke: "switch" | "lock") {
  const app = await login(true);
  await app.type("id:search", "登录 Login");
  await app.press("id:search-submit");
  await app.waitFor("text:摘要已加载");
  await app.press("id:summary-row-0");
  await app.press("id:detail-read-Password");
  await app.waitFor("id:detail-copy");
  await app.press("id:detail-arm");
  await app.press("id:detail-read-UserName");
  await app.press("id:detail-wait");
  await app.waitFor("text:审计 详情屏障已到达");
  await app.press("id:detail-copy");
  await app.waitFor("text:LOCKED_OR_BUSY");
  if (revoke === "lock") await app.press("id:detail-lock");
  else {
    await app.press("id:detail-back");
    await app.press("id:summary-row-0");
  }
  await app.press("id:release-barrier");
  expect(app.texts()).not.toContain("synthetic-user");
  expect(app.texts()).not.toContain("用户名 / 邮箱已读取");
  return app;
}

test("详情在途字段切换后丢弃旧回复", async () => {
  const app = await staleReply("switch");
  await app.press("id:detail-read-UserName");
  await app.waitFor("text:synthetic-user");
  expect(app.texts()).toContain("synthetic-user");
});

test("详情在途锁库后丢弃旧回复", async () => {
  const app = await staleReply("lock");
  expect(app.shows("id:entry-detail")).toBe(false);
});

test("空标题详情使用无标题与无字头像", async () => {
  const app = await login();
  let found = false;
  for (let page = 0; page < 18 && !found; page++) {
    for (let row = 0; row < 2 && !found; row++) {
      if (!app.shows(`id:summary-row-${row}`)) continue;
      await app.press(`id:summary-row-${row}`);
      found = app.texts().includes("（无标题）");
      if (!found) await app.press("id:detail-back");
    }
    if (!found) {
      await app.press("id:next-page");
      await app.waitFor("text:摘要已加载");
    }
  }
  expect(found).toBe(true);
  expect(app.texts()).toContain("无");
  expect(app.texts()).not.toContain("·");
  await app.press("id:detail-read-UserName");
  await app.waitFor("id:detail-unavailable-UserName");
  expect(app.texts()).toContain("（空值）");
  expect(app.shows("id:detail-read-UserName")).toBe(false);
});

test("忙时字段错误就近反馈，重试成功后清除", async () => {
  const app = await login(true);
  await app.type("id:search", "登录 Login");
  await app.press("id:search-submit");
  await app.waitFor("text:摘要已加载");
  await app.press("id:summary-row-0");
  await app.press("id:detail-arm");
  await app.press("id:detail-read-UserName");
  await app.press("id:detail-wait");
  await app.waitFor("text:审计 详情屏障已到达");
  await app.press("id:detail-read-URL");
  await app.waitFor("text:LOCKED_OR_BUSY");
  expect(app.shows("id:detail-error-URL")).toBe(true);
  expect(app.shows("id:detail-read-URL")).toBe(true);
  expect(app.shows("id:detail-unavailable-URL")).toBe(false);
  expect(app.texts().filter(text => text === "尚未读取").length).toBe(4);
  await app.press("id:release-barrier");
  await app.waitFor("text:synthetic-user");
  await app.press("id:detail-read-URL");
  await app.waitFor("id:detail-unavailable-URL");
  expect(app.shows("id:detail-error-URL")).toBe(false);
  expect(app.shows("id:detail-read-URL")).toBe(false);
  await app.press("id:detail-back");
  await app.press("id:summary-row-0");
  expect(app.texts()).not.toContain("LOCKED_OR_BUSY");
  expect(app.shows("id:detail-error-URL")).toBe(false);
});

test("宽屏切换条目保持列表，详情不保留已读状态", async () => {
  const app = await login();
  await app.setViewport(1280, 1600);
  await app.press("id:summary-row-0");
  expect(app.shows("id:summary-row-1")).toBe(true);
  await app.press("id:detail-read-Password");
  await app.waitUntil(() => !app.texts().includes("读取中"));
  await app.press("id:summary-row-1");
  expect(app.shows("id:entry-detail")).toBe(true);
  expect(app.shows("id:summary-row-0")).toBe(true);
  expect(app.texts().filter(text => text === "尚未读取").length).toBe(4);
  expect(app.texts()).not.toContain("隐藏");
  expect(app.texts()).not.toContain("密码已读取");
  expect(app.texts()).not.toContain("未保存此字段");
});
