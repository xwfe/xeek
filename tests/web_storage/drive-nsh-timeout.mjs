// K093：仅在测试网络响应中延迟/丢弃回复，不改生产 Worker 协议或超时值。
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { startServer } from "./server.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const output = resolve(process.argv[2]);
await mkdir(output, { recursive: false });
const { server, origin } = await startServer({
  root: join(ROOT, "tests/nsh_candidate/.nsh/out/keex 合成实验"), wasm: true,
});
const report = { status: "running", cases: [] };
let browser;
try {
  browser = await chromium.launch({ headless: true,
    ...(process.env.CHROME ? { executablePath: process.env.CHROME } : { channel: "chrome" }) });
  for (const mode of ["ready", "open", "page", "ui-page", "ui-detail", "ui-global"]) {
    const context = await browser.newContext({ viewport: { width: 1024, height: 1800 } });
    let intercepted = 0;
    const pageErrors = [];
    await context.route("**/kdbx-worker.js", async route => {
      const response = await route.fetch();
      let body = await response.text();
      intercepted++;
      if (mode === "ready") {
        const marker = "postMessage({ ready: true });";
        assert.equal(body.split(marker).length, 2);
        body = body.replace(marker, "setTimeout(() => postMessage({ ready: true }), 12000);");
      } else {
        const marker = "onmessage = ({ data: { id, op, args } }) => {";
        assert.equal(body.split(marker).length, 2);
        const drop = mode === "open" ? 'if (op === "open") return;' : mode === "ui-detail" ?
          'if (op === "field" && ++timeoutFields > 2) { setTimeout(() => postMessage({ id, ok: true, value: "late-field", ms: 0 }), 12000); return; }' :
          `if (op === "page" && ++timeoutPages > ${mode === "ui-page" || mode === "ui-global" ? 2 : 1}) { setTimeout(() => postMessage({ id, ok: true, value: [], ms: 0 }), 12000); return; }`;
        body = "let timeoutPages = 0, timeoutFields = 0;\n" + body.replace(marker, marker + drop);
      }
      await route.fulfill({ response, body });
    });
    const page = await context.newPage();
    page.setDefaultTimeout(90_000);
    page.on("pageerror", error => pageErrors.push(String(error)));
    const cdp = await context.newCDPSession(page);
    await page.goto(origin);
    await page.getByText("合成样本待解锁", { exact: true }).waitFor();
    let result;
    if (mode.startsWith("ui-")) {
      await page.getByTestId("vault-password").locator("input").fill("keex-synthetic-V41-VAULT");
      await page.getByTestId("unlock").click();
      await page.getByText("摘要已加载", { exact: true }).waitFor();
      if (mode === "ui-global") {
        await page.getByTestId("global-open").click();
        await page.getByTestId("global-query").locator("input").fill("登录 Login");
        await page.getByTestId("global-submit").click();
        await page.getByTestId("global-result-0").waitFor();
        await page.getByTestId("global-query").locator("input").fill("合成");
      } else {
        await page.getByTestId("search").locator("input").fill("登录 Login");
        await page.getByTestId("search-submit").click();
        await page.getByText("摘要已加载", { exact: true }).waitFor();
      }
      if (mode === "ui-detail") {
        await page.getByTestId("summary-row-0").click();
        await page.getByTestId("detail-read-UserName").click();
        await page.getByText("synthetic-user", { exact: true }).waitFor();
        await page.getByTestId("detail-read-Password").click();
        await page.getByTestId("detail-copy").waitFor();
        assert.notEqual(await page.getByTestId("detail-value-Password").innerText(), "尚未读取");
      } else if (mode !== "ui-global") {
        await page.getByTestId("read").click();
        await page.getByText("单字段已读取", { exact: true }).waitFor();
        assert.notEqual(await page.getByTestId("field").locator("input").inputValue(), "");
      }
      const started = Date.now();
      await page.getByTestId(mode === "ui-global" ? "global-submit" : mode === "ui-detail" ? "detail-read-URL" : "next-page").click();
      if (mode === "ui-global") {
        await page.getByText("WORKER_TIMEOUT · 先解锁密码库", { exact: true }).waitFor();
        assert.equal(await page.getByTestId("global-result-0").count(), 0);
        assert.equal(await page.getByTestId("global-query").locator("input").inputValue(), "");
        await page.getByTestId("global-close").click();
      }
      await page.getByText("WORKER_TIMEOUT", { exact: true }).waitFor();
      assert.equal(await page.getByTestId("field").locator("input").inputValue(), "");
      assert.equal(await page.getByTestId("vault-password").locator("input").inputValue(), "");
      assert.equal(await page.getByText("（无标题）", { exact: true }).count(), 0);
      assert.equal(await page.getByText("登录 Login", { exact: true }).count(), 0);
      assert.equal(await page.getByTestId("entry-detail").count(), 0);
      assert.equal(await page.getByText("synthetic-user", { exact: true }).count(), 0);
      result = { code: "WORKER_TIMEOUT", elapsedMs: Date.now() - started, ui: "cleared" };
      await page.screenshot({ path: join(output, `timeout-${mode}-locked.png`), fullPage: true });
    } else {
      const realms = [];
      for (const frame of page.frames()) {
        if (await frame.evaluate(() => Boolean(globalThis.__nsh_browser_realm?.modules.has("keex/vault")))) realms.push(frame);
      }
      assert.equal(realms.length, 1, "NSH native modules live in the app iframe realm");
      result = await realms[0].evaluate(async mode => {
        const { VaultSession } = globalThis.__nsh_browser_realm.modules.get("keex/vault");
        const session = new VaultSession();
        const ticket = session.beginUnlock();
        let started = performance.now();
        let code = "ERROR_NO_TIMEOUT";
        try {
          await session.unlock(ticket, "keex-synthetic-V41-VAULT");
          if (mode === "page") {
            const first = await session.page(ticket, "", 0, 2);
            if (!first.rows.length) throw new Error("ERROR_EMPTY_VAULT");
            started = performance.now();
            await session.page(ticket, "", 2, 2);
          }
        } catch (error) { code = error.message; }
        const elapsedMs = performance.now() - started;
        let oldTicket = "ERROR_AUTH";
        try { await session.page(ticket, "", 0, 2); }
        catch (error) { oldTicket = error.message; }
        return { code, elapsedMs, oldTicket };
      }, mode);
      assert.equal(result.oldTicket, "STALE_SESSION", "timeout must revoke the issued epoch");
    }
    assert.equal(result.code, "WORKER_TIMEOUT");
    assert.ok(result.elapsedMs >= (mode === "open" ? 60_000 : 10_000) - 250, "production timeout duration");
    assert.equal(intercepted, 1);
    // 延迟的ready/page回复本来将在12秒发送；终止后不得让会话复活。
    if (mode !== "open") await page.waitForTimeout(2500);
    const workers = page.workers().filter(worker => worker.url() === `${origin}/kdbx-worker.js`).length;
    const targets = (await cdp.send("Target.getTargets")).targetInfos.filter(target =>
      target.type === "worker" && target.url === `${origin}/kdbx-worker.js`).length;
    assert.equal(workers, 0);
    assert.equal(targets, 0);
    assert.deepEqual(pageErrors, []);
    const record = { mode, ...result, workers, cdpWorkers: targets, pageErrors };
    report.cases.push(record);
    console.log(JSON.stringify(record));
    await context.close();
  }
  report.status = "pass";
} catch (error) {
  report.status = "fail";
  report.error = String(error.stack ?? error);
  console.error(report.error);
  process.exitCode = 1;
} finally {
  await writeFile(join(output, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser?.close();
  await new Promise(resolve => server.close(resolve));
}
