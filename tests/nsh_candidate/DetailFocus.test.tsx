import { expect, test } from "nsh/test";
import { openSized } from "./open";

for (const width of [390, 1280]) {
  for (const search of [false, true]) {
    test(`详情返回按钮键盘激活与来源项恢复 ${width} ${search ? "搜索" : "列表"}`, async () => {
      const app = await openSized("./App.tsx", { platform: "linux", width, height: 900 });
      if (!app) return;
      await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
      await app.press("id:unlock");
      await app.waitFor("text:摘要已加载");
      if (!search) {
        await app.type("id:search", "登录 Login");
        await app.press("id:search-submit");
        await app.waitFor("text:摘要已加载");
      }
      if (search) {
        await app.press("id:global-open");
        await app.type("id:global-query", "登录 Login");
        await app.press("id:global-submit");
        await app.waitFor("id:global-result-0");
      }
      await app.press(search ? "id:global-result-0" : "id:summary-row-0");
      await app.waitFor("id:entry-detail");
      await app.keyboard.press("enter");
      expect(app.shows("id:entry-detail")).toBe(false);
      if (search) expect(app.shows("id:global-search")).toBe(true);
      await app.keyboard.press("enter");
      expect(app.shows("id:entry-detail")).toBe(true);
      expect(app.shows("id:detail-heading >> text:登录 Login")).toBe(true);
      await app.keyboard.press("escape");
      expect(app.shows("id:entry-detail")).toBe(false);
      await app.keyboard.press("enter");
      expect(app.shows("id:entry-detail")).toBe(true);
      expect(app.shows("id:detail-heading >> text:登录 Login")).toBe(true);
    });
  }
}
