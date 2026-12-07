import { expect, test } from "nsh/test";
import { openApp as open, openSized } from "./open";

test("金融提醒只展示合成示例，通知文案可展开收起", async () => {
  const app = await open("./App.tsx", { width: 1280, height: 900 });
  await app.press("id:tab-3");
  expect(app.shows("id:reminder-card")).toBe(true);
  expect(app.texts()).toContain("合成订阅续费");
  expect(app.texts()).toContain("示例 · 未接入");
  expect(app.shows("id:reminder-notification-preview")).toBe(false);
  await app.press("id:reminder-preview-toggle");
  expect(app.texts()).toContain("你有一项 keex 维护事项待处理。");
  expect(app.texts()).toContain("通知文案示例 · 未发送");
  await app.press("id:reminder-preview-toggle");
  expect(app.shows("id:reminder-notification-preview")).toBe(false);
  expect(app.requests().length).toBe(0);
  expect(Object.keys(app.storage()).length).toBe(0);
});

test("设置提醒中心键盘打开、预览和返回入口", async () => {
  const app = await openSized("./App.tsx", { platform: "linux", width: 1280, height: 900 });
  if (!app) return;
  await app.press("id:tab-4");
  await app.press("id:reminder-center-open");
  expect(app.shows("id:reminder-center")).toBe(true);
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.shows("id:reminder-notification-preview")).toBe(true);
  await app.keyboard.press("escape");
  expect(app.shows("id:reminder-center")).toBe(false);
  await app.keyboard.press("enter");
  expect(app.shows("id:reminder-center")).toBe(true);
  expect(app.shows("id:reminder-notification-preview")).toBe(false);
});

for (const width of [390, 900, 1280]) {
  test(`提醒示例不跨导航保存 ${width}`, async () => {
    const app = await openSized("./App.tsx", { width, height: 900 });
    if (!app) return;
    await app.press("id:tab-3");
    expect(app.shows("id:reminder-card")).toBe(true);
    await app.press("id:tab-4");
    await app.press("id:reminder-center-open");
    expect(app.shows("id:reminder-card")).toBe(true);
    await app.press("id:reminder-preview-toggle");
    await app.press("id:tab-3");
    expect(app.shows("id:reminder-notification-preview")).toBe(false);
    expect(app.requests().length).toBe(0);
    expect(Object.keys(app.storage()).length).toBe(0);
  });
}
