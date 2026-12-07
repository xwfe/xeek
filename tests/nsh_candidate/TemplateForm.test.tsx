import { expect, test } from "nsh/test";
import { openApp as open, openSized } from "./open";

for (const width of [390, 900, 1280]) {
  test(`页头新增四页一致并恢复键盘焦点 ${width}`, async () => {
    const app = await openSized("./App.tsx", { platform: "linux", width, height: 900 });
    if (!app) return;
    expect(app.shows("id:app-header")).toBe(true);
    for (let index = 0; index < 4; index++) {
      await app.press(`id:tab-${index}`);
      expect(app.shows("id:new-open")).toBe(true);
      await app.press("id:new-open");
      expect(app.shows("id:new-open")).toBe(false);
      await app.type("id:form-title", "合成页头草稿");
      await app.press("id:form-close");
      await app.keyboard.press("enter");
      expect(app.shows("id:template-form")).toBe(true);
      expect(app.value("id:form-title")).toBe("");
      await app.keyboard.press("escape");
      await app.keyboard.press("enter");
      expect(app.shows("id:template-form")).toBe(true);
      await app.press("id:form-close");
    }
    await app.press("id:tab-4");
    expect(app.shows("id:new-open")).toBe(false);
    expect(app.requests().length).toBe(0);
  });
}

test("表单禁用保存、清空与关闭后不保留输入", async () => {
  const app = await open("./App.tsx");
  await app.press("id:new-open");
  expect(app.enabled("id:form-save")).toBe(false);
  expect(app.texts()).toContain("生成器 · 未接入");
  await app.type("id:form-title", "合成登录预览");
  await app.type("id:form-password", "synthetic-form-value");
  await app.press("id:form-clear");
  expect(app.value("id:form-title")).toBe("");
  expect(app.value("id:form-password")).toBe("");
  await app.type("id:form-password", "synthetic-form-value");
  await app.press("id:form-close");
  await app.press("id:new-open");
  expect(app.value("id:form-password")).toBe("");
  expect(app.requests().length).toBe(0);
  expect(Object.keys(app.storage()).length).toBe(0);
});

test("四种导航模板及设置无新增，切换丢弃草稿", async () => {
  const app = await open("./App.tsx");
  for (const [index, title] of ["登录信息", "动态口令", "证件", "银行卡"].entries()) {
    await app.press(`id:tab-${index}`);
    await app.press("id:new-open");
    expect(app.texts()).toContain(`新增${title}`);
    expect(app.value("id:form-title")).toBe("");
    expect(app.enabled("id:form-save")).toBe(false);
    await app.type("id:form-title", "合成草稿");
  }
  await app.press("id:tab-4");
  expect(app.shows("id:template-form")).toBe(false);
  expect(app.shows("id:new-open")).toBe(false);
  await app.press("id:tab-0");
  await app.press("id:new-open");
  expect(app.value("id:form-title")).toBe("");
});

test("表单锁库撤权并清空，宿主撤权也清空", async () => {
  const app = await open("./App.tsx");
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  await app.press("id:new-open");
  await app.type("id:form-password", "synthetic-form-value");
  await app.press("id:form-lock");
  expect(app.shows("id:template-form")).toBe(false);
  expect(app.texts()).toContain("已锁库");
  await app.press("id:read");
  expect(app.value("id:field")).toBe("");
  expect(app.texts()).toContain("已锁库");
  await app.press("id:new-open");
  expect(app.value("id:form-password")).toBe("");
  await app.type("id:form-password", "synthetic-form-value");
  await app.host.send("keex.revoke");
  expect(app.shows("id:template-form")).toBe(false);
  await app.press("id:new-open");
  expect(app.value("id:form-password")).toBe("");
});

test("表单 Escape 从输入框关闭并把键盘焦点还给新增", async () => {
  const app = await openSized("./App.tsx", { platform: "linux", width: 1280, height: 900 });
  if (!app) return;
  await app.press("id:new-open");
  await app.type("id:form-title", "合成键盘预览");
  await app.keyboard.press("escape");
  expect(app.shows("id:template-form")).toBe(false);
  await app.keyboard.press("enter");
  expect(app.shows("id:template-form")).toBe(true);
  expect(app.value("id:form-title")).toBe("");
});
