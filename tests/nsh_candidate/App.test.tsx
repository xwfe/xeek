import { expect, test } from "nsh/test";
import { openApp as open, openSized } from "./open";

test("五导航图文与未接入分类", async () => {
  const app = await open("./App.tsx", { width: 390, height: 844 });
  expect(app.texts()).toContain("演示邮箱（合成）");
  expect(app.shows("id:nav-bottom")).toBe(true);
  for (let index = 0; index < 5; index++) expect(app.shows(`id:nav-icon-${index}`)).toBe(true);
  expect(app.texts()).toContain("金融");
  expect(app.texts()).not.toContain("银行");
  for (const [index, categories] of [
    ["动态口令", "通行密钥", "恢复码", "SSH 密钥"],
    ["身份证", "护照", "驾照", "自定义证件"],
    ["银行卡", "金融账户", "电子钱包", "证券账户", "订阅"],
  ].entries()) {
    await app.press(`id:tab-${index + 1}`);
    for (const category of categories) expect(app.texts()).toContain(category);
    expect(app.texts()).toContain("未接入");
    await app.press(`id:category-${categories.length - 1}`);
    expect(app.texts().filter(text => text === categories.at(-1)).length).toBe(2);
  }
  await app.press("id:tab-4");
  for (const label of ["密码库", "同步与备份", "提醒中心", "自动填充", "安全检查"]) expect(app.texts()).toContain(label);
  expect(app.texts().filter(text => text === "未接入").length).toBe(8);
  expect(app.texts()).not.toContain("已同步");
});

for (const width of [719, 720, 1099, 1100]) {
  test(`布局断点 ${width}`, async () => {
    const app = await openSized("./App.tsx", { width, height: 900 });
    if (!app) return;
    expect(app.shows(width < 720 ? "id:nav-bottom" : "id:nav-sidebar")).toBe(true);
    await app.press("id:tab-3");
    expect(app.shows("id:category-single")).toBe(true);
    expect(app.shows("id:category-columns")).toBe(false);
    expect(app.shows("id:category-filters")).toBe(true);
    expect(app.shows("id:category-content")).toBe(true);
    expect(app.shows("id:category-empty")).toBe(true);
    await app.press("id:tab-4");
    expect(app.shows(width >= 1100 ? "id:settings-columns" : "id:settings-single")).toBe(true);
  });
}
