import { expect, open, test } from "nsh/test";

test("详情 Escape 在焦点位于详情外时仍关闭详情", async () => {
  const app = await open("./DetailEscapeApp.tsx", { platform: "linux" });
  await app.press("id:open-detail");
  expect(app.shows("id:entry-detail")).toBe(true);
  expect(app.texts()).toContain("焦点：详情外");
  await app.keyboard.press("escape");
  expect(app.shows("id:entry-detail")).toBe(false);
  expect(app.texts()).toContain("返回次数：1");
});

test("详情 Escape 绑定关闭后释放且重新打开不重复触发", async () => {
  const app = await open("./DetailEscapeApp.tsx", { platform: "linux" });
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
