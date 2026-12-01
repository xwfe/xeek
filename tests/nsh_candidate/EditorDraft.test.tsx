import { expect, open, test } from "nsh/test";

test("全局搜索和详情保留用户名草稿，锁库仍清空", async () => {
  const app = await open("./App.tsx");
  await app.type("id:vault-password", "keex-synthetic-V41-VAULT");
  await app.press("id:unlock");
  await app.waitFor("text:摘要已加载");
  await app.type("id:search", "登录 Login");
  await app.press("id:search-submit");
  await app.waitFor("text:摘要已加载");
  await app.type("id:field", "synthetic-username-draft");
  await app.press("id:global-open");
  await app.type("id:global-query", "登录");
  await app.press("id:global-submit");
  await app.waitFor("text:本页 1 项");
  await app.press("id:global-open");
  expect(app.value("id:field")).toBe("synthetic-username-draft");
  await app.press("id:summary-row-0");
  await app.press("id:detail-back");
  expect(app.value("id:field")).toBe("synthetic-username-draft");
  await app.press("id:lock");
  expect(app.value("id:field")).toBe("");
});
