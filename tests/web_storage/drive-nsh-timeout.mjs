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
  const modes = ["ready", "open", "page", "ui-page", "ui-detail", "ui-global",
    "ui-crash-page", "ui-trap-detail", "ui-send-global", "ui-messageerror-detail",
    "ui-exit-page", "ui-idle-crash", "ui-idle-messageerror", "ui-unlock",
    "ui-unlock-spawn", "ui-unlock-ready", "ui-unlock-open", "ui-malformed-detail"];
  for (const mode of process.argv[3] ? [process.argv[3]] : modes) {
    assert.ok(modes.includes(mode));
    const fault = modes.indexOf(mode) >= 6;
    const surface = mode.endsWith("global") ? "ui-global" : mode.endsWith("detail") || mode.startsWith("ui-idle-") ? "ui-detail" : mode;
    const code = mode === "ui-unlock" ? "UNLOCK_FAILED" : fault && mode !== "ui-exit-page" ? "WORKER_FAILED" : "WORKER_TIMEOUT";
    const context = await browser.newContext({ viewport: { width: 1024, height: 1800 } });
    let intercepted = 0;
    const pageErrors = [];
    await context.addInitScript(mode => {
      const Original = Worker;
      globalThis.Worker = class extends Original {
        constructor(...args) {
          if (mode === "ui-unlock-spawn" && globalThis.__faultWorker) throw new DOMException("synthetic spawn failure", "SecurityError");
          super(...args); globalThis.__faultWorker = this;
        }
        postMessage(message, ...rest) {
          if (mode === "ui-send-global" && message.op === "page" && ++this.pages > 2) throw new DOMException("synthetic send failure", "DataCloneError");
          if (mode === "ui-messageerror-detail" && message.op === "field" && message.args.field === "URL") {
            queueMicrotask(() => this.dispatchEvent(new MessageEvent("messageerror")));
            return;
          }
          return super.postMessage(message, ...rest);
        }
        pages = 0;
      };
    }, mode);
    await context.route("**/kdbx-worker.js", async route => {
      const response = await route.fetch();
      let body = await response.text();
      intercepted++;
      if (fault) {
        const marker = 'onmessage = ({ data: { id, op, args } }) => {';
        assert.equal(body.split(marker).length, 2);
        let inject = "";
        if (mode === "ui-crash-page") inject = 'if (op === "page" && ++faultPages > 2) { setTimeout(() => { throw new Error("SYNTHETIC_WORKER_CRASH"); }); return; }';
        if (mode === "ui-exit-page") inject = 'if (op === "page" && ++faultPages > 2) { close(); return; }';
        if (mode === "ui-idle-crash") inject = 'if (op === "field" && ++faultFields === 2) setTimeout(() => { throw new Error("SYNTHETIC_WORKER_CRASH"); }, 700);';
        if (mode === "ui-unlock-open" && intercepted === 2) inject = 'if (op === "open") { setTimeout(() => { throw new Error("SYNTHETIC_WORKER_CRASH"); }); return; }';
        if (mode === "ui-malformed-detail") inject = 'if (op === "field" && args.field === "URL") { postMessage({ id, ok: true, value: null }); return; }';
        if (mode === "ui-unlock-ready" && intercepted === 2) {
          const ready = "postMessage({ ready: true });";
          assert.equal(body.split(ready).length, 2);
          body = body.replace(ready, 'throw new Error("SYNTHETIC_WORKER_CRASH");');
        }
        if (mode === "ui-trap-detail") {
          const field = 'field: ({ entry, field }) => vault.field(entry, field),';
          assert.equal(body.split(field).length, 2);
          body = body.replace(field, 'field: ({ entry, field }) => { if (field === "URL") throw new WebAssembly.RuntimeError("SYNTHETIC_TRAP"); return vault.field(entry, field); },');
        }
        body = 'let faultPages = 0, faultFields = 0;\n' + body.replace(marker, marker + inject);
      } else if (mode === "ready") {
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
      if (surface === "ui-global") {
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
      if (surface === "ui-detail") {
        await page.getByTestId("summary-row-0").click();
        await page.getByTestId("detail-read-UserName").click();
        await page.getByText("synthetic-user", { exact: true }).waitFor();
        await page.getByTestId("detail-read-Password").click();
        await page.getByTestId("detail-copy").waitFor();
        assert.notEqual(await page.getByTestId("detail-value-Password").innerText(), "尚未读取");
      } else if (surface !== "ui-global") {
        await page.getByTestId("read").click();
        await page.getByText("单字段已读取", { exact: true }).waitFor();
        assert.notEqual(await page.getByTestId("field").locator("input").inputValue(), "");
      }
      const started = Date.now();
      if (mode === "ui-idle-messageerror") {
        const frames = page.frames();
        let sent = 0;
        for (const frame of frames) sent += await frame.evaluate(() => {
          if (!globalThis.__faultWorker) return 0;
          globalThis.__faultWorker.dispatchEvent(new MessageEvent("messageerror"));
          return 1;
        });
        assert.equal(sent, 1);
      } else if (mode.startsWith("ui-unlock")) {
        await page.getByTestId("vault-password").locator("input").fill(mode === "ui-unlock" ? "wrong-synthetic" : "keex-synthetic-V41-VAULT");
        await page.getByTestId("unlock").click();
      } else if (!mode.startsWith("ui-idle-")) {
        await page.getByTestId(surface === "ui-global" ? "global-submit" : surface === "ui-detail" ? "detail-read-URL" : "next-page").click();
      }
      if (surface === "ui-global") {
        await page.getByText(`${code} · 先解锁密码库`, { exact: true }).waitFor({ timeout: fault ? 5000 : 90000 });
        assert.equal(await page.getByTestId("global-result-0").count(), 0);
        assert.equal(await page.getByTestId("global-query").locator("input").inputValue(), "");
        await page.getByTestId("global-close").click();
      }
      if (fault && mode !== "ui-exit-page") {
        await page.waitForTimeout(1200);
        assert.equal(await page.getByText(code, { exact: true }).count(), 1,
          `expected ${code}; pageErrors: ${JSON.stringify(pageErrors)}; visible UI: ${(await page.locator("body").innerText()).slice(-2000)}`);
      } else await page.getByText(code, { exact: true }).waitFor();
      assert.equal(await page.getByTestId("field").locator("input").inputValue(), "");
      assert.equal(await page.getByTestId("vault-password").locator("input").inputValue(), "");
      assert.equal(await page.getByTestId("search").locator("input").inputValue(), "");
      assert.equal(await page.getByTestId("vault-state").innerText(), "授权：已锁库");
      assert.equal(await page.getByText("（无标题）", { exact: true }).count(), 0);
      assert.equal(await page.getByText("登录 Login", { exact: true }).count(), 0);
      assert.equal(await page.getByTestId("entry-detail").count(), 0);
      assert.equal(await page.getByText("synthetic-user", { exact: true }).count(), 0);
      await page.getByTestId("global-open").click();
      assert.equal(await page.getByTestId("global-submit").getAttribute("aria-disabled"), "true");
      assert.equal(await page.getByTestId("global-query").locator("input").inputValue(), "");
      assert.equal(await page.getByTestId("global-result-0").count(), 0);
      await page.getByText("先解锁密码库", { exact: true }).waitFor();
      result = { code, elapsedMs: Date.now() - started, ui: "cleared", searchDisabled: true };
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
    assert.equal(result.code, code);
    if (code === "WORKER_TIMEOUT") assert.ok(result.elapsedMs >= (mode === "open" ? 60_000 : 10_000) - 250, "production timeout duration");
    assert.equal(intercepted, mode.startsWith("ui-unlock") && mode !== "ui-unlock-spawn" ? 2 : 1);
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
