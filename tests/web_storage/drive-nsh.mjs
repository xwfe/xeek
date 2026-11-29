// K093 Chrome：真实 UI → Worker → 下载，receipt 的 ID 来自成功的编辑 RPC。
// CHROME=/path/to/chrome node drive-nsh.mjs /persistent/new/output-directory
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { startServer } from "./server.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "../..");
const output = resolve(process.argv[2] ?? join(HERE, "results", `nsh-chrome-${Date.now()}`));
await mkdir(output, { recursive: false });
const report = { steps: [], httpErrors: [], networkErrors: [], consoleErrors: [], pageErrors: [] };
function log(step, detail = {}) {
  const record = { step, ...detail };
  report.steps.push(record);
  console.log(JSON.stringify(record));
}
const { server, origin } = await startServer({
  root: join(ROOT, "tests/nsh_candidate/.nsh/out/keex 合成实验"), wasm: true,
});
let browser;
let context;
let page;
try {
  browser = await chromium.launch({ headless: true,
    ...(process.env.CHROME ? { executablePath: process.env.CHROME } : { channel: "chrome" }) });
  context = await browser.newContext({ acceptDownloads: true, viewport: { width: 1024, height: 1800 } });
  await context.addInitScript(() => {
    window.__k093 = { edits: [], csp: [] };
    document.addEventListener("securitypolicyviolation", event => {
      window.__k093.csp.push({ directive: event.effectiveDirective, blocked: event.blockedURI });
    });
    // 被动观察实际 Worker 成功回复；不记录口令、字段值或库内容，不改变消息。
    const pending = new WeakMap();
    const original = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...rest) {
      if (!pending.has(this)) {
        const entries = new Map();
        pending.set(this, entries);
        this.addEventListener("message", ({ data }) => {
          if (!entries.has(data.id)) return;
          const entry = entries.get(data.id);
          entries.delete(data.id);
          if (data.ok === true) window.__k093.edits.push(entry);
        });
      }
      if (message?.op === "setUsername") pending.get(this).set(message.id, message.args.entry);
      return original.call(this, message, ...rest);
    };
  });
  page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send("Network.enable");
  cdp.on("Network.responseReceived", ({ response, type }) => {
    if (response.status >= 400) report.networkErrors.push({ url: response.url, status: response.status, type });
  });
  page.setDefaultTimeout(120_000);
  page.on("response", response => {
    if (response.status() >= 400) report.httpErrors.push({ url: response.url(), status: response.status() });
  });
  page.on("console", message => { if (message.type() === "error") report.consoleErrors.push(message.text()); });
  page.on("pageerror", error => report.pageErrors.push(String(error)));
  const input = id => page.getByTestId(id).locator("input");
  const press = id => page.getByTestId(id).click();
  const status = text => page.getByText(text, { exact: true }).waitFor({ state: "visible" });
  const workerCount = () => page.workers().filter(worker => worker.url().endsWith("/kdbx-worker.js")).length;
  async function workers(expected) {
    const deadline = Date.now() + 15_000;
    while (workerCount() !== expected && Date.now() < deadline) {
      await new Promise(resolve => setTimeout(resolve, 50));
    }
    assert.equal(workerCount(), expected, "live K070 Worker count");
  }
  await page.goto(origin);
  await status("合成样本待解锁");
  log("loaded", { chrome: browser.version(), origin });
  for (const count of [0, 1000, 10000]) {
    const sample = count ? `scale-${count}` : "baseline";
    const password = count ? `keex-synthetic-M41-SCALE-${count}-SMALL` : "keex-synthetic-V41-VAULT";
    if (count) { await press(`sample-${count}`); await status("样本已切换"); }
    await input("vault-password").fill(password);
    await press("unlock");
    await status("摘要已加载");
    assert.equal(await input("vault-password").inputValue(), "");
    await workers(1);
    log(`${sample}:unlock`, { workers: workerCount() });
    await press("next-page");
    await page.getByText(new RegExp(`^计时 ${sample} offset=${count ? 50 : 2} `)).waitFor();
    await status("摘要已加载");
    log(`${sample}:next-page`);
    await input("search").fill("impossible-title-k091");
    await press("search-submit");
    await status("无匹配摘要");
    log(`${sample}:search-empty`);
    await input("search").fill(count ? "合成集中关联账户" : "登录 Login");
    await press("search-submit");
    await status("摘要已加载");
    log(`${sample}:search-hit`);
    await press("read");
    await status("单字段已读取");
    const value = await input("field").inputValue();
    if (!count) assert.equal(value, "synthetic-user");
    log(`${sample}:read`, { value });
    await input("field").fill("synthetic-nsh-edit");
    const before = await page.evaluate(() => window.__k093.edits.length);
    await press("edit");
    await status("单字段已修改");
    const edits = await page.evaluate(() => window.__k093.edits);
    assert.equal(edits.length, before + 1, "successful Worker setUsername reply");
    const entry = edits.at(-1);
    assert.match(entry, /^[0-9a-f-]{32,36}$/i);
    log(`${sample}:edit`, { entry, source: "successful Worker setUsername RPC" });
    await input("vault-password").fill(password);
    const downloading = page.waitForEvent("download");
    await press("save");
    const download = await downloading;
    await status("已保存新副本");
    const copy = `copy-${sample}.kdbx`;
    await download.saveAs(join(output, copy));
    assert.equal(await download.failure(), null);
    await writeFile(join(output, `receipt-${sample}.json`), JSON.stringify({ sample, copy, entry }) + "\n", { flag: "wx" });
    log(`${sample}:download`, { copy, entry });
    await press("stale");
    await status("旧句柄已拒绝");
    await workers(0);
    assert.equal(await input("field").inputValue(), "");
    assert.equal(await input("vault-password").inputValue(), "");
    assert.equal(await page.getByText("synthetic-nsh-edit", { exact: true }).count(), 0);
    log(`${sample}:stale-rejected`, { workers: workerCount() });
  }
  await press("sample-baseline");
  await input("vault-password").fill("wrong-synthetic");
  await press("unlock");
  await status("UNLOCK_FAILED");
  await workers(0);
  log("wrong-password:UNLOCK_FAILED", { workers: workerCount() });
  await input("vault-password").fill("keex-synthetic-V41-VAULT");
  await press("cancel-unlock");
  await status("取消回调已拒绝");
  await workers(0);
  log("cancel-unlock:取消回调已拒绝", { workers: workerCount() });
  const targets = (await cdp.send("Target.getTargets")).targetInfos
    .filter(target => target.type === "worker" && target.url === `${origin}/kdbx-worker.js`);
  assert.equal(targets.length, 0);
  log("lock:CDP-no-K070-worker", { count: targets.length });
  report.csp = await page.evaluate(() => window.__k093.csp);
  assert.deepEqual(report.csp, []);
  assert.equal(report.consoleErrors.filter(message => /content.security.policy|violat.*directive/i.test(message)).length, 0);
  assert.deepEqual(report.pageErrors, []);
  log("CSP:zero-violations", { events: report.csp.length });
  log("http-errors", { responses: report.httpErrors, network: report.networkErrors, consoleErrors: report.consoleErrors });
  await page.screenshot({ path: join(output, "chrome-final.png"), fullPage: true });
  report.status = "pass";
} catch (error) {
  report.status = "fail";
  report.error = String(error.stack ?? error);
  console.error(report.error);
  if (page) {
    await page.screenshot({ path: join(output, "failure.png"), fullPage: true }).catch(() => {});
    await writeFile(join(output, "failure-dom.html"), await page.content()).catch(() => {});
  }
  process.exitCode = 1;
} finally {
  await writeFile(join(output, "report.json"), JSON.stringify(report, null, 2) + "\n");
  await browser?.close();
  await new Promise(resolve => server.close(resolve));
  console.log("report " + join(output, "report.json"));
}
