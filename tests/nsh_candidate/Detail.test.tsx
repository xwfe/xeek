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
  expect(app.texts()).toContain("•••• •••• ••••");
  await app.press("id:detail-read-UserName");
  await app.waitFor("text:用户名 / 邮箱已读取");
  expect(app.texts()).toContain("synthetic-user");
  await app.press("id:detail-read-Password");
  await app.waitFor("text:密码已读取");
  expect(app.texts()).toContain("隐藏密码");
  expect(app.texts()).not.toContain("•••• •••• ••••");
  await app.press("id:detail-read-Password");
  expect(app.texts()).toContain("•••• •••• ••••");
  expect(app.texts()).not.toContain("隐藏密码");
  await app.press("id:detail-copy");
  await app.waitFor("text:已复制到实验私有剪贴板");
  expect(app.texts()).toContain("•••• •••• ••••");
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
  await app.waitFor("text:用户名 / 邮箱已读取");
  await app.press("id:detail-read-Password");
  await app.waitFor("text:密码已读取");
  await app.press("id:detail-lock");
  await app.waitFor("text:已锁库");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.texts()).not.toContain("synthetic-user");
  expect(app.texts()).not.toContain("隐藏密码");
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  await app.press("id:summary-row-0");
  expect(app.texts()).not.toContain("synthetic-user");
  expect(app.texts()).toContain("•••• •••• ••••");
});

test("详情在途字段切换和锁库后均丢弃旧回复", async () => {
  for (const revoke of ["switch", "lock"]) {
    const app = await login(true);
    await app.type("id:search", "登录 Login");
    await app.press("id:search-submit");
    await app.waitFor("text:摘要已加载");
    await app.press("id:summary-row-0");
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
    if (revoke === "switch") {
      await app.press("id:detail-read-UserName");
      await app.waitFor("text:用户名 / 邮箱已读取");
      expect(app.texts()).toContain("synthetic-user");
    } else expect(app.shows("id:entry-detail")).toBe(false);
  }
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
});

test("宽屏切换条目保持列表，详情不保留已读状态", async () => {
  const app = await login();
  await app.setViewport(1280, 1600);
  await app.press("id:summary-row-0");
  expect(app.shows("id:summary-row-1")).toBe(true);
  await app.press("id:detail-read-Password");
  await app.waitUntil(() => app.texts().includes("密码已读取") || app.texts().includes("未保存此字段"));
  await app.press("id:summary-row-1");
  expect(app.shows("id:entry-detail")).toBe(true);
  expect(app.shows("id:summary-row-0")).toBe(true);
  expect(app.texts()).toContain("•••• •••• ••••");
  expect(app.texts()).not.toContain("隐藏密码");
  expect(app.texts()).not.toContain("密码已读取");
  expect(app.texts()).not.toContain("未保存此字段");
});
