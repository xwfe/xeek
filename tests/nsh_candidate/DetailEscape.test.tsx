import { expect, test } from "nsh/test";
import { openSized } from "./open";

test("宽屏搜索详情 Escape 先关详情再关搜索", async () => {
  const app = await openSized("./App.tsx", { width: 1280, height: 900 });
  if (!app) return;
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  await app.press("id:global-open");
  await app.type("id:global-query", "登录 Login");
  await app.press("id:global-submit");
  await app.waitFor("id:global-result-0");
  await app.press("id:global-result-0");
  await app.waitFor("id:entry-detail");
  await app.keyboard.press("escape");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.shows("id:global-search")).toBe(true);
  await app.keyboard.press("escape");
  expect(app.shows("id:global-search")).toBe(false);
});

test("详情 Escape 在焦点位于详情外时仍关闭详情", async () => {
  const app = await openSized("./DetailEscapeApp.tsx", { platform: "linux" });
  if (!app) return;
  await app.press("id:open-detail");
  expect(app.shows("id:entry-detail")).toBe(true);
  expect(app.texts()).toContain("焦点：详情外");
  await app.keyboard.press("escape");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.texts()).toContain("返回次数：1");
});

test("详情 Escape 绑定关闭后释放且重新打开不重复触发", async () => {
  const app = await openSized("./DetailEscapeApp.tsx", { platform: "linux" });
  if (!app) return;
  await app.press("id:open-detail");
  await app.keyboard.press("escape");
  expect(app.shows("id:entry-detail")).toBe(false);
  await app.keyboard.press("escape");
  expect(app.texts()).toContain("返回次数：1");
  expect(app.texts()).toContain("外部 Escape：1");
  await app.press("id:open-detail");
  await app.keyboard.press("escape");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.texts()).toContain("返回次数：2");
  expect(app.texts()).toContain("外部 Escape：1");
});
