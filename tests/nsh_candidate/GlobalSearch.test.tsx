import { expect, test } from "nsh/test";
import { openApp as open, openSized } from "./open";

async function login(security = false) {
  const app = await open(security ? "./SecurityApp.tsx" : "./App.tsx");
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  return app;
}

test("未解锁的全局搜索就近提示", async () => {
  const app = await open("./App.tsx");
  await app.press("id:global-open");
  expect(app.enabled("id:global-submit")).toBe(false);
  expect(app.texts()).toContain("收起搜索");
  expect(app.shows("id:global-group")).toBe(false);
  await app.type("id:global-query", "登录");
  await app.submit("id:global-query");
  await app.waitFor("text:先解锁密码库");
  expect(app.shows("id:global-result-0")).toBe(false);
  expect(app.texts()).not.toContain("LOCKED_OR_BUSY");
  await app.keyboard.press("escape");
  expect(app.shows("id:vault-password")).toBe(true);
});

test("跨导航搜索命中并打开最小详情", async () => {
  const app = await login();
  await app.press("id:tab-2");
  await app.press("id:global-open");
  await app.type("id:global-query", "登录 Login");
  await app.submit("id:global-query");
  await app.waitFor("id:global-result-0");
  expect(app.enabled("id:global-submit")).toBe(true);
  expect(app.shows("id:global-group")).toBe(true);
  expect(app.texts()).toContain("验证 · 未接入　证件 · 未接入　金融 · 未接入");
  await app.press("id:global-result-0");
  expect(app.shows("id:entry-detail")).toBe(true);
  expect(app.texts()[1]).toBe("密码");
  expect(app.texts()).toContain("返回搜索");
  expect(app.texts().filter(text => text === "尚未读取").length).toBe(4);
  await app.press("id:detail-back");
  expect(app.value("id:global-query")).toBe("登录 Login");
  expect(app.shows("id:global-result-0")).toBe(true);
  await app.press("id:global-open");
  expect(app.shows("id:global-search")).toBe(false);
  expect(app.shows("id:summary-list")).toBe(true);
  expect(app.texts()).not.toContain("收起搜索");
});

test("全局搜索无匹配不伪造分类结果", async () => {
  const app = await login();
  await app.press("id:global-open");
  await app.type("id:global-query", "keex-no-match-9824");
  await app.press("id:global-submit");
  await app.waitFor("text:无匹配条目");
  expect(app.shows("id:global-group")).toBe(false);
  expect(app.shows("id:global-result-0")).toBe(false);
});

test("全局搜索锁库清空搜索词、结果与详情", async () => {
  const app = await login();
  await app.press("id:global-open");
  await app.type("id:global-query", "登录 Login");
  await app.press("id:global-submit");
  await app.waitFor("id:global-result-0");
  await app.press("id:global-result-0");
  await app.press("id:detail-read-UserName");
  await app.waitFor("text:synthetic-user");
  await app.press("id:detail-lock");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.shows("id:global-result-0")).toBe(false);
  expect(app.value("id:global-query")).toBe("");
  expect(app.enabled("id:global-submit")).toBe(false);
  expect(app.shows("id:global-group")).toBe(false);
  expect(app.texts()).not.toContain("synthetic-user");
});

test("全局搜索关闭或锁库后丢弃迟到页回复", async () => {
  for (const action of ["global-close", "global-lock"]) {
    const app = await login(true);
    await app.press("id:global-arm");
    await app.press("id:global-open");
    await app.type("id:global-query", "登录 Login");
    await app.press("id:global-submit");
    await app.press("id:detail-wait");
    await app.waitFor("text:审计 详情屏障已到达");
    await app.press(`id:${action}`);
    await app.press("id:release-barrier");
    if (action === "global-close") await app.press("id:global-open");
    expect(app.shows("id:global-result-0")).toBe(false);
    expect(app.value("id:global-query")).toBe("");
  }
});

test("全局搜索回车提交、点按结果与 Escape 返回", async () => {
  const app = await login();
  await app.press("id:global-open");
  await app.type("id:global-query", "登录 Login");
  await app.keyboard.press("enter");
  await app.waitFor("id:global-result-0");
  await app.press("id:global-result-0");
  await app.waitFor("id:entry-detail");
  await app.keyboard.press("escape");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.shows("id:global-search")).toBe(true);
  expect(app.value("id:global-query")).toBe("登录 Login");
  await app.keyboard.press("escape");
  expect(app.shows("id:global-search")).toBe(false);
});

test("全局搜索回车提交与键盘打开、Escape 返回", async () => {
  const app = await openSized("./App.tsx", { platform: "linux", width: 390, height: 844 });
  if (!app) return;
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  await app.press("id:global-open");
  await app.type("id:global-query", "登录 Login");
  await app.keyboard.press("enter");
  await app.waitFor("id:global-result-0");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  await app.waitFor("id:entry-detail");
  await app.keyboard.press("escape");
  expect(app.shows("id:global-search")).toBe(true);
  await app.keyboard.press("escape");
  expect(app.shows("id:global-search")).toBe(false);
});
