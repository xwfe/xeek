import { cleanup, effect, host, lifecycle, Scroll, setAccessibilityFocus, signal, Text, View, wakeCount, type ViewRef } from "nsh";
import { Input } from "nsh/base";
import { VaultSession } from "keex/vault";
import { palette } from "./theme";
import { Button, buttonFocus, Card, fieldFocus, fieldStyle, Row } from "./ui";
import { EntryDetail } from "./EntryDetail";
import { GlobalSearch } from "./GlobalSearch";

export function VaultPanel(props: { controls?: boolean; columns?: boolean; active?: boolean; globalSearch?: boolean; closeSearch?: () => void; openPassword?: () => void; onAudit?: (code: string) => void; lockRequest?: number; onClearUi?: () => void } = {}) {
  const session = new VaultSession();
  const password = signal("");
  const query = signal("");
  const value = signal("");
  const status = signal("合成样本待解锁");
  const rows = signal<{ id: string; title: string }[]>([]);
  const sample = signal("baseline");
  const timing = signal("");
  const race = signal("");
  const clipboard = signal("empty");
  const detail = signal<{ id: string; title: string } | undefined>(undefined);
  const detailValues = signal<Record<string, string>>({});
  const detailPending = signal<Record<string, boolean>>({});
  const detailErrors = signal<Record<string, string>>({});
  const detailMessage = signal("");
  const passwordShown = signal(false);
  const globalQuery = signal("");
  const globalRows = signal<{ id: string; title: string }[]>([]);
  const globalMessage = signal("输入标题搜索");
  const globalBusy = signal(false);
  const unlocked = signal(false);
  const globalOffset = signal(0);
  let globalEpoch = 0;
  const rowRefs = new Map<string, ViewRef>();
  let headingRef: ViewRef | undefined;
  let returnFocus = "";
  let detailEpoch = 0;
  let passwordEpoch = 0;
  let retainedTicket: { binding: number; epoch: number } | undefined;
  let retainedEntry = "";
  let firstCopy: number | undefined;
  let previousTicket: { binding: number; epoch: number } | undefined;
  let previousEntry = "";
  let ticket: { binding: number; epoch: number } | undefined;
  let selected = "";
  let editorEpoch = 0;
  let offset = 0;
  let uiEpoch = 0;
  const pageSize = () => sample() === "baseline" ? 2 : 50;

  function clearGlobal() {
    globalEpoch++;
    globalRows.set([]);
    globalQuery.set("");
    globalBusy.set(false);
    globalOffset.set(0);
    globalMessage.set("输入标题搜索");
  }
  let lastSearch = false;
  let lastActive = true;
  effect(() => {
    const searching = !!props.globalSearch;
    const active = props.active !== false;
    if (searching !== lastSearch || (active !== lastActive && !searching)) {
      clearDetail();
      clearGlobal();
      if (searching && !ticket) globalMessage.set("先解锁密码库");
    }
    lastSearch = searching;
    lastActive = active;
  });
  function closeGlobal() { clearDetail(); clearGlobal(); props.closeSearch?.(); }
  function changeGlobal(text: string) {
    globalEpoch++;
    clearDetail();
    globalQuery.set(text);
    globalRows.set([]);
    globalBusy.set(false);
    globalOffset.set(0);
    globalMessage.set(ticket ? "输入标题后搜索" : "先解锁密码库");
  }
  async function searchGlobal(start: number) {
    if (globalBusy()) return;
    if (!ticket) { globalMessage.set("先解锁密码库"); return; }
    const text = globalQuery().trim();
    if (!text) { globalMessage.set("输入标题搜索"); return; }
    clearDetail();
    const current = ticket;
    const generation = ++globalEpoch;
    const valid = () => generation === globalEpoch && current === ticket && !!props.globalSearch;
    globalRows.set([]);
    globalOffset.set(start);
    globalBusy.set(true);
    globalMessage.set("搜索中");
    try {
      const result = await session.page(current, text, start, 20);
      if (!valid()) return;
      globalRows.set(result.rows);
      globalMessage.set(result.rows.length ? `本页 ${result.rows.length} 项` : "无匹配条目");
    } catch (error) {
      if (revokesUi(errorCode(error))) throw error;
      if (valid()) globalMessage.set(errorCode(error));
    } finally { if (valid()) globalBusy.set(false); }
  }

  function clearDetail() {
    detailEpoch++;
    passwordEpoch++;
    detailValues.set({});
    detailPending.set({});
    detailErrors.set({});
    detailMessage.set("");
    passwordShown.set(false);
    detail.set(undefined);
  }
  function focusHeading(node: ViewRef) {
    headingRef = node;
    node.focus();
    setAccessibilityFocus(node);
    node.reveal({ vertical: "nearest", animated: false });
  }
  effect(() => { if (detail() && headingRef) focusHeading(headingRef); });
  function openDetail(row: { id: string; title: string }) {
    clearDetail();
    if (props.globalSearch) props.openPassword?.();
    detail.set(row);
  }
  function closeDetail() {
    returnFocus = detail()?.id ?? "";
    clearDetail();
    const node = rowRefs.get(returnFocus);
    if (node) { node.focus(); setAccessibilityFocus(node); node.reveal({ vertical: "nearest", animated: false }); }
  }
  async function readDetail(key: string) {
    const entry = detail();
    const current = ticket;
    if (!entry || !current || detailPending()[key]) return;
    const generation = detailEpoch;
    const secretGeneration = passwordEpoch;
    const valid = () => generation === detailEpoch && current === ticket && detail()?.id === entry.id
      && (key !== "Password" || secretGeneration === passwordEpoch && passwordShown());
    detailPending.set({ ...detailPending(), [key]: true });
    detailErrors.set({ ...detailErrors(), [key]: "" });
    try {
      const result = await session.readField(current, entry.id, key);
      if (!valid()) return;
      detailValues.set({ ...detailValues(), [key]: result });
    } catch (error) {
      if (revokesUi(errorCode(error))) throw error;
      if (valid()) detailErrors.set({ ...detailErrors(), [key]: errorCode(error) === "FIELD_NOT_FOUND" ? "未保存此字段" : errorCode(error) });
    } finally {
      if (valid()) detailPending.set({ ...detailPending(), [key]: false });
    }
  }
  function togglePassword() {
    if (passwordShown() && (detailPending().Password || "Password" in detailValues())) {
      passwordEpoch++;
      passwordShown.set(false);
      const { Password: removed, ...rest } = detailValues();
      detailValues.set(rest);
      detailPending.set({ ...detailPending(), Password: false });
      detailMessage.set("");
    } else {
      detailMessage.set("");
      passwordShown.set(true);
      void run(() => readDetail("Password"));
    }
  }
  async function copyDetail() {
    const entry = detail();
    if (!entry || !ticket) return;
    const generation = detailEpoch;
    await session.copySecret(ticket, entry.id);
    if (generation === detailEpoch) detailMessage.set("已复制");
  }

  function errorCode(error: unknown) {
    const code = (error as Error).message;
    return ["STALE_SESSION", "SESSION_INACTIVE", "FIELD_NOT_FOUND", "LOCKED_OR_BUSY", "UNLOCK_FAILED", "WORKER_TIMEOUT", "WORKER_FAILED", "NO_EDIT"].includes(code) ? code : "OPERATION_FAILED";
  }

  function revokesUi(code: string) {
    return ["WORKER_TIMEOUT", "WORKER_FAILED", "UNLOCK_FAILED", "STALE_SESSION", "SESSION_INACTIVE"].includes(code);
  }
  function showFailure(code: string) {
    if (revokesUi(code)) lock();
    status.set(code);
    if (props.globalSearch) globalMessage.set(revokesUi(code) ? `${code} · 先解锁密码库` : code);
    if (detail()) detailMessage.set(code);
  }
  function watchFailure() {
    const epoch = uiEpoch;
    session.onFailure(code => { if (epoch === uiEpoch) showFailure(code); });
  }

  async function run(action: () => Promise<void>) {
    const epoch = uiEpoch;
    try { await action(); }
    catch (error) {
      if (epoch === uiEpoch) {
        const code = errorCode(error);
        showFailure(code);
      }
    }
  }
  async function page() {
    setEditorTarget("");
    rows.set([]);
    if (!ticket) return;
    clearDetail();
    const epoch = uiEpoch;
    const editor = editorEpoch;
    status.set("加载中");
    const started = Date.now();
    const result = await session.page(ticket, query(), offset, pageSize());
    const bridge = Date.now() - started;
    if (epoch !== uiEpoch || editor !== editorEpoch) return;
    rows.set(result.rows);
    setEditorTarget(result.rows[0]?.id ?? "");
    retainedTicket = ticket;
    retainedEntry = selected;
    timing.set(`计时 ${sample()} offset=${offset} core_ms=${result.coreMs.toFixed(3)} bridge_ms=${bridge}`);
    status.set(result.rows.length ? "摘要已加载" : "无匹配摘要");
  }
  function setEditorTarget(entry: string) {
    editorEpoch++;
    selected = entry;
    value.set("");
  }
  function clearUi() {
    props.onClearUi?.();
    uiEpoch++;
    clearDetail();
    clearGlobal();
    globalMessage.set("先解锁密码库");
    ticket = undefined;
    unlocked.set(false);
    setEditorTarget("");
    rows.set([]);
    query.set("");
    password.set("");
    timing.set("");
    status.set("已锁库");
    clipboard.set(session.clipboardStatus());
  }
  function lock() {
    session.lock();
    clearUi();
  }
  let lastLockRequest = props.lockRequest ?? 0;
  effect(() => {
    const request = props.lockRequest ?? 0;
    if (request !== lastLockRequest) { lastLockRequest = request; lock(); }
  });
  function selectSample(name: string) {
    previousTicket = ticket;
    previousEntry = selected;
    lock();
    session.selectSample(name);
    sample.set(name);
    query.set("");
    offset = 0;
    status.set("样本已切换");
  }
  let lastWake = wakeCount();
  effect(() => {
    const active = lifecycle() === "active";
    session.setActive(active);
    if (!active) clearUi();
    const wake = wakeCount();
    if (wake !== lastWake) { lastWake = wake; lock(); }
  });
  // 宿主在 lifecycle() 覆盖不到的系统状态（如 Android 最近任务）主动撤权。
  host.on("keex.revoke", lock);
  cleanup(() => { lock(); session.releaseBarrier(); });

  function audit(code: string) { race.set(code); props.onAudit?.(code); }
  async function startRace(kind: string) {
    if (kind !== "unlock" && (!ticket || !selected)) { audit("LOCKED_OR_BUSY"); return; }
    const secret = password();
    if (kind === "unlock") { clearUi(); watchFailure(); }
    const epoch = uiEpoch;
    try {
      session.armBarrier(kind);
      const pending = kind === "unlock" ? session.unlock(session.beginUnlock(), secret)
        : kind === "read" ? session.readField(ticket!, selected, "UserName")
        : kind === "page" ? session.page(ticket!, "", 0, 2)
        : kind === "copy" ? session.copySecret(ticket!, selected)
        : session.saveCopy(ticket!, password());
      password.set("");
      const completion = pending.then(() => audit("RACE_DELIVERED"), error => {
        if (epoch === uiEpoch) showFailure(errorCode(error));
        audit(errorCode(error)); session.releaseBarrier();
      });
      await session.waitBarrier();
      audit("屏障已到达");
      await completion;
    } catch (error) { if (epoch === uiEpoch) showFailure(errorCode(error)); audit(errorCode(error)); session.releaseBarrier(); }
  }
  // 状态点：失败（错误文案或 Rust 错误码）用警示色，进行中和待解锁用弱化色，其余用强调色。
  const statusColor = () => /^(错误|[A-Z_]+$)/.test(status()) ? palette().warning
    : /中$|待解锁$/.test(status()) ? palette().muted : palette().accent;
  return <View style={{ gap: 12 }}>
    <View style={{ flexDirection: props.columns ? "row" : "column", gap: 20 }}>
    {props.globalSearch && (!detail() || props.columns) && <GlobalSearch query={globalQuery()} rows={globalRows()} message={globalMessage()} offset={globalOffset()} busy={globalBusy()} unlocked={unlocked()}
      change={changeGlobal} search={start => void run(() => searchGlobal(start))} close={closeGlobal} escape={() => detail() ? closeDetail() : closeGlobal()} lock={lock} open={openDetail}
      rowRef={(id, node) => { rowRefs.set(id, node); if (returnFocus === id) { returnFocus = ""; node.focus(); setAccessibilityFocus(node); } }} />}
    {!props.globalSearch && props.active !== false && (!detail() || props.columns) && <View style={{ flex: props.columns ? 1 : undefined, minWidth: 0, gap: 12 }}>
    <Card title="密码库">
      <View style={{ flexDirection: "row", padding: 3, borderRadius: 10, backgroundColor: palette().raised }}>
        <View testID="sample-baseline" role="button" accessibilityState={{ selected: sample() === "baseline" }} activeStyle={{ opacity: 0.6 }} focusStyle={buttonFocus()} focusVisibleStyle={buttonFocus()} accessibilityLabel="基础库" onPress={() => selectSample("baseline")} style={{ flex: 1, minHeight: 36, borderRadius: 8, alignItems: "center", justifyContent: "center", backgroundColor: sample() === "baseline" ? palette().surface : "transparent" }}>
          <Text style={{ fontSize: 13, fontWeight: sample() === "baseline" ? "600" : "400", color: sample() === "baseline" ? palette().text : palette().muted }}>基础库</Text>
        </View>
        <View testID="sample-1000" role="button" accessibilityState={{ selected: sample() === "scale-1000" }} activeStyle={{ opacity: 0.6 }} focusStyle={buttonFocus()} focusVisibleStyle={buttonFocus()} accessibilityLabel="一千条" onPress={() => selectSample("scale-1000")} style={{ flex: 1, minHeight: 36, borderRadius: 8, alignItems: "center", justifyContent: "center", backgroundColor: sample() === "scale-1000" ? palette().surface : "transparent" }}>
          <Text style={{ fontSize: 13, fontWeight: sample() === "scale-1000" ? "600" : "400", color: sample() === "scale-1000" ? palette().text : palette().muted }}>一千条</Text>
        </View>
        <View testID="sample-10000" role="button" accessibilityState={{ selected: sample() === "scale-10000" }} activeStyle={{ opacity: 0.6 }} focusStyle={buttonFocus()} focusVisibleStyle={buttonFocus()} accessibilityLabel="一万条" onPress={() => selectSample("scale-10000")} style={{ flex: 1, minHeight: 36, borderRadius: 8, alignItems: "center", justifyContent: "center", backgroundColor: sample() === "scale-10000" ? palette().surface : "transparent" }}>
          <Text style={{ fontSize: 13, fontWeight: sample() === "scale-10000" ? "600" : "400", color: sample() === "scale-10000" ? palette().text : palette().muted }}>一万条</Text>
        </View>
      </View>
      <Input testID="vault-password" masked value={password()} onChange={({ value }) => password.set(value)} placeholder="合成口令" accessibilityLabel="口令" style={fieldStyle()} focusStyle={fieldFocus()} />
      <Row>
        <Button testID="unlock" label="解锁" kind="primary" grow onPress={() => {
      const secret = password();
      clearUi();
      watchFailure();
      return run(async () => {
      status.set("解锁中");
      const epoch = uiEpoch;
      const pending = session.unlock(session.beginUnlock(), secret);
      const opened = await pending;
      if (epoch !== uiEpoch) return;
      ticket = opened;
      unlocked.set(true);
      offset = 0;
      await page();
    });
    }} />
        <Button testID="save" label="另存副本" kind="ghost" grow onPress={() => run(async () => {
      if (!ticket) return;
      const epoch = uiEpoch;
      const pending = session.saveCopy(ticket, password());
      password.set("");
      await pending;
      if (epoch !== uiEpoch) return;
      status.set("已保存新副本");
    })} />
        <Button testID="lock" label="锁库" kind="ghost" onPress={lock} />
      </Row>
      <Row>
        <View style={{ width: 8, height: 8, borderRadius: 4, backgroundColor: statusColor() }} />
        <Text style={{ fontSize: 13, color: palette().text }}>{status()}</Text>
        <Text testID="vault-state" style={{ fontSize: 13, color: palette().muted }}>{unlocked() ? "授权：已解锁" : "授权：已锁库"}</Text>
      </Row>
    </Card>
    <Card title="条目">
      <Row>
        <View style={{ flex: 1 }}>
          <Input testID="search" value={query()} onChange={({ value }) => query.set(value)} placeholder="搜索标题" accessibilityLabel="搜索标题" autoCapitalize="none" autoCorrect={false} style={fieldStyle()} focusStyle={fieldFocus()} />
        </View>
        <Button testID="search-submit" label="搜索" kind="ghost" onPress={() => run(async () => { offset = 0; await page(); })} />
      </Row>
      <Scroll testID="summary-list" style={{ height: Math.min(Math.max(rows().length, 1), 3) * 44, borderRadius: 10, backgroundColor: palette().raised }}>
        {rows().length === 0 && <Text style={{ padding: 12, fontSize: 13, color: palette().muted }}>解锁后显示标题摘要</Text>}
        {rows().map((row, index) => (
          <View testID={`summary-row-${index}`} role="button" focusable accessibilityLabel={`查看${row.title.trim() || "（无标题）"}的详情`}
            accessibilityState={{ selected: detail()?.id === row.id }} onPress={() => openDetail(row)}
            ref={node => { rowRefs.set(row.id, node); if (returnFocus === row.id) { returnFocus = ""; node.focus(); setAccessibilityFocus(node); } }}
            focusStyle={{ borderWidth: 2, borderColor: palette().accent }}
            style={{ flexDirection: "row", alignItems: "center", gap: 10, minHeight: 44, paddingHorizontal: 12, borderBottomWidth: 1, borderColor: palette().line, backgroundColor: detail()?.id === row.id ? palette().soft : "transparent" }}>
            <View style={{ width: 28, height: 28, borderRadius: 14, alignItems: "center", justifyContent: "center", backgroundColor: palette().soft }}>
              <Text accessibilityElementsHidden style={{ fontSize: 13, fontWeight: "600", color: palette().accent }}>{row.title.trim().slice(0, 1) || "无"}</Text>
            </View>
            <View style={{ flex: 1 }}><Text style={{ fontSize: 15, color: palette().text }}>{row.title.trim() || "（无标题）"}</Text></View>
          </View>
        ))}
      </Scroll>
      <Row>
        <Button testID="previous-page" label="上一页" kind="ghost" grow onPress={() => run(async () => { offset = Math.max(0, offset - pageSize()); await page(); })} />
        <Button testID="next-page" label="下一页" kind="ghost" grow onPress={() => run(async () => { offset += pageSize(); await page(); })} />
      </Row>
    </Card>
    </View>}
    {detail() && <View style={{ flex: props.columns ? 1 : undefined, minWidth: 0 }}>
      <EntryDetail entry={detail()!} values={detailValues()} pending={detailPending()} errors={detailErrors()} shown={passwordShown()} message={detailMessage()} columns={props.columns}
        heading={focusHeading} back={closeDetail} backLabel={props.globalSearch ? "返回搜索" : undefined} lock={lock} read={key => void run(() => readDetail(key))} toggle={togglePassword} copy={() => void run(copyDetail)} />
    </View>}
    {!detail() && !props.globalSearch && props.active !== false && <View style={{ flex: props.columns ? 1 : undefined, gap: 12 }}>
    <Card title="首条用户名">
      <Input testID="field" value={value()} onChange={({ value: text }) => value.set(text)} placeholder="读取后可编辑" accessibilityLabel="用户名" autoCapitalize="none" autoCorrect={false} style={fieldStyle()} focusStyle={fieldFocus()} />
      <Row>
        <Button testID="read" label="读取" kind="ghost" grow onPress={() => run(async () => {
      if (!ticket || !selected) return;
      const epoch = uiEpoch;
      const editor = editorEpoch;
      const field = await session.readField(ticket, selected, "UserName");
      if (epoch !== uiEpoch || editor !== editorEpoch) return;
      value.set(field);
      status.set("单字段已读取");
    })} />
        <Button testID="edit" label="修改" kind="primary" grow onPress={() => run(async () => {
      if (!ticket || !selected) return;
      const epoch = uiEpoch;
      const editor = editorEpoch;
      await session.setUsername(ticket, selected, value());
      if (epoch !== uiEpoch || editor !== editorEpoch) return;
      status.set("单字段已修改");
    })} />
      </Row>
    </Card>
    <Card title="实验检查">
      <Row>
        <Button testID="cancel-unlock" label="立即取消" kind="quiet" grow onPress={() => run(async () => {
      const pending = session.unlock(session.beginUnlock(), password());
      lock();
      try { await pending; status.set("错误：取消后仍解锁"); }
      catch (error) { status.set((error as Error).message === "STALE_SESSION" ? "取消回调已拒绝" : "错误：取消类型不符"); }
    })} />
        <Button testID="stale" label="锁库后旧句柄" kind="quiet" grow onPress={() => run(async () => {
      if (!ticket || !selected) return;
      const old = ticket;
      const entry = selected;
      lock();
      const pending = session.readField(old, entry, "UserName");
      try { await pending; status.set("错误：旧句柄放行"); }
      catch (error) { status.set((error as Error).message === "STALE_SESSION" ? "旧句柄已拒绝" : "错误：拒绝类型不符"); }
    })} />
        <Button testID="sample-stale" label="切库旧句柄" kind="quiet" grow onPress={() => run(async () => {
      if (!previousTicket || !previousEntry) return;
      try { await session.readField(previousTicket, previousEntry, "UserName"); status.set("错误：切库旧句柄放行"); }
      catch (error) { status.set((error as Error).message === "STALE_SESSION" ? "切库旧句柄已拒绝" : "错误：切库拒绝类型不符"); }
    })} />
      </Row>
      {timing() ? <Text style={{ fontSize: 11, color: palette().muted }}>{timing()}</Text> : null}
    </Card>
    </View>}
    </View>
    {props.controls && <Card title="生命周期与剪贴板实验">
      <Button testID="global-arm" label="全局搜索屏障" kind="quiet" onPress={() => session.armBarrier("page")} />
      <Row>
        <Button testID="detail-arm" label="详情读取屏障" kind="quiet" onPress={() => session.armBarrier("read")} />
        <Button testID="detail-wait" label="等待详情屏障" kind="quiet" onPress={() => void run(async () => { await session.waitBarrier(); audit("详情屏障已到达"); })} />
      </Row>
      <Row>
        {["unlock", "read", "page", "save", "copy"].map(kind => <Button testID={`race-${kind}`} label={`屏障 ${kind}`} kind="quiet" grow onPress={() => startRace(kind)} />)}
      </Row>
      <Row>
        <Button testID="release-barrier" label="释放屏障" kind="quiet" grow onPress={() => session.releaseBarrier()} />
        <Button testID="probe-retained" label="保留票据" kind="quiet" grow onPress={() => run(async () => {
          if (!retainedTicket) return;
          try { await session.readField(retainedTicket, retainedEntry, "UserName"); status.set("ERROR_AUTH"); }
          catch (error) { status.set(errorCode(error)); }
        })} />
        <Button testID="sensitive-error" label="哨兵错误" kind="quiet" grow onPress={() => run(async () => { if (ticket) session.sensitiveError(ticket); })} />
      </Row>
      <Row>
        <Button testID="copy-secret" label="复制密码" kind="quiet" grow onPress={() => run(async () => {
          if (!ticket || !selected) return;
          const version = await session.copySecret(ticket, selected);
          if (firstCopy === undefined) firstCopy = version;
          clipboard.set(session.clipboardStatus());
          audit(`COPY_${version}`);
        })} />
        <Button testID="copy-sentinel" label="复制哨兵" kind="quiet" grow onPress={() => run(async () => {
          if (!ticket) return;
          session.copySentinel(ticket);
          clipboard.set(session.clipboardStatus());
        })} />
        <Button testID="old-expiry" label="旧版过期" kind="quiet" grow onPress={() => { if (firstCopy !== undefined) session.expireClipboardVersion(firstCopy); clipboard.set(session.clipboardStatus()); }} />
      </Row>
      <Row>
        <Button testID="external-copy" label="外部另复制" kind="quiet" grow onPress={() => { session.clipboardExternalCopy(false); clipboard.set(session.clipboardStatus()); }} />
        <Button testID="external-same" label="外部同内容" kind="quiet" grow onPress={() => { session.clipboardExternalCopy(true); clipboard.set(session.clipboardStatus()); }} />
        <Button testID="clock-600" label="+600ms" kind="quiet" grow onPress={() => { session.advanceClipboardClock(600); clipboard.set(session.clipboardStatus()); }} />
        <Button testID="clock-400" label="+400ms" kind="quiet" grow onPress={() => { session.advanceClipboardClock(400); clipboard.set(session.clipboardStatus()); }} />
      </Row>
      <Text style={{ fontSize: 12, color: palette().muted }}>{`剪贴板 ${clipboard()}`}</Text>
      <Text style={{ fontSize: 12, color: palette().muted }}>{race()}</Text>
    </Card>}
  </View>;
}
