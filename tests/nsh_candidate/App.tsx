import { mount, safeArea, Scroll, setAccessibilityFocus, signal, Text, View, type ViewRef } from "nsh";
import { layout, palette } from "./theme";
import { Button, buttonFocus, CategoryPage, NavIcon } from "./ui";
import { VaultPanel } from "./VaultPanel";
import { ReminderCard, ReminderSettings } from "./ReminderPreview";
import { TemplateForm } from "./TemplateForm";

const tabs = ["密码", "验证", "证件", "金融", "设置"];

function App() {
  const selected = signal(0);
  const globalSearch = signal(false);
  const formOpen = signal(false);
  const draft = signal<Record<string, string>>({});
  const lockRequest = signal(0);
  let returnToNew = false;
  function discardForm() { draft.set({}); formOpen.set(false); }
  function closeForm() { returnToNew = true; discardForm(); }
  let searchButton: ViewRef | undefined;
  function closeSearch() {
    globalSearch.set(false);
    if (searchButton) { searchButton.focus(); setAccessibilityFocus(searchButton); }
  }
  const nav = (
    <View testID={layout().sidebar ? "nav-sidebar" : "nav-bottom"} role="tablist" style={{
      flexDirection: layout().sidebar ? "column" : "row", gap: layout().sidebar ? 4 : 0,
      width: layout().sidebar ? 200 : undefined, padding: layout().sidebar ? 12 : 0,
      paddingTop: layout().sidebar ? safeArea().top + 20 : 6, paddingBottom: safeArea().bottom + (layout().sidebar ? 12 : 6),
      borderColor: palette().line, borderTopWidth: layout().sidebar ? 0 : 1, borderRightWidth: layout().sidebar ? 1 : 0,
      backgroundColor: palette().side,
    }}>
      {layout().sidebar && <Text style={{ fontSize: 22, fontWeight: "700", color: palette().text, paddingHorizontal: 12, paddingBottom: 16 }}>keex</Text>}
      {tabs.map((tab, index) => (
        <View testID={`tab-${index}`} role="tab" accessibilityLabel={tab} accessibilityState={{ selected: selected() === index }} activeStyle={{ opacity: 0.6 }} focusStyle={buttonFocus()} focusVisibleStyle={buttonFocus()} onPress={() => { discardForm(); globalSearch.set(false); selected.set(index); }} style={{
          flex: layout().sidebar ? undefined : 1, minHeight: layout().sidebar ? 48 : 58, paddingHorizontal: layout().sidebar ? 12 : 0, borderRadius: 10,
          borderWidth: 2, borderColor: "transparent",
          flexDirection: layout().sidebar ? "row" : "column", gap: 5, justifyContent: layout().sidebar ? "flex-start" : "center", alignItems: "center",
          backgroundColor: selected() === index ? palette().soft : "transparent",
        }}>
          <View testID={`nav-icon-${index}`} accessibilityElementsHidden><NavIcon index={index} tint={selected() === index ? palette().accent : palette().muted} /></View>
          <Text style={{ fontSize: layout().sidebar ? 15 : 12, fontWeight: selected() === index ? "600" : "400", color: selected() === index ? palette().accent : palette().muted }}>{tab}</Text>
        </View>
      ))}
    </View>
  );
  return (
    <View style={{ flex: 1, flexDirection: layout().sidebar ? "row-reverse" : "column", backgroundColor: palette().bg }}>
      <View style={{ flex: 1, paddingTop: safeArea().top }}>
        <View testID="app-header" style={{ width: "100%", flexDirection: "row", alignItems: "center", gap: 10, paddingHorizontal: layout().inset, paddingVertical: 20 }}>
          {!layout().sidebar && <Text style={{ fontSize: 22, fontWeight: "700", color: palette().text }}>keex</Text>}
          <View style={{ flex: 1 }}>
            <Text testID="app-heading" role="header" style={{ fontSize: layout().sidebar ? 28 : 24, fontWeight: "700", color: palette().text }}>{tabs[selected()]}</Text>
            {!layout().sidebar && <Text style={{ fontSize: 11, color: palette().muted }}>L0 合成数据</Text>}
          </View>
          <Button testID="global-open" label={globalSearch() ? "收起搜索" : "搜索"} accessibilityLabel={globalSearch() ? "收起全局搜索" : "搜索全部分类"} selected={globalSearch()} expanded={globalSearch()} visibleFocus kind="ghost" nodeRef={node => { searchButton = node; }} onPress={() => { discardForm(); globalSearch() ? closeSearch() : globalSearch.set(true); }} />
          {!globalSearch() && !formOpen() && selected() < 4 && <Button testID="new-open" label="新增" visibleFocus kind="primary" accessibilityLabel="新增资料模板预览"
            nodeRef={node => { if (returnToNew) { returnToNew = false; node.focus(); node.reveal({ vertical: "nearest", animated: false }); setAccessibilityFocus(node); } }}
            onPress={() => { draft.set({}); formOpen.set(true); }} />}
          {layout().sidebar && <View style={{ paddingHorizontal: 10, paddingVertical: 4, borderRadius: 999, backgroundColor: palette().soft }}>
            <Text style={{ fontSize: 12, fontWeight: "500", color: palette().accent }}>L0 合成数据</Text>
          </View>}
        </View>
        <Scroll style={{ flex: 1 }} keyboardDismissMode="on-drag" keyboardShouldPersistTaps="handled">
          <View style={{ width: "100%", gap: 12, paddingHorizontal: layout().inset, paddingBottom: "env(keyboard-inset-height)" }}>
            {selected() === 0 && !globalSearch() && !formOpen() && <Text style={{ fontSize: 13, color: palette().muted }}>演示邮箱（合成）</Text>}
            <VaultPanel active={selected() === 0 && !formOpen()} globalSearch={globalSearch()} closeSearch={closeSearch} openPassword={() => selected.set(0)} columns={layout().columns} lockRequest={lockRequest()} onClearUi={discardForm} />
            {formOpen() && <TemplateForm template={selected()} values={draft()} change={(id, value) => { if (formOpen()) draft.set({ ...draft(), [id]: value }); }}
              clear={() => draft.set({})} close={closeForm} lock={() => { lockRequest.set(lockRequest() + 1); closeForm(); }} />}
            {!globalSearch() && !formOpen() && selected() === 1 && <CategoryPage categories={["动态口令", "通行密钥", "恢复码", "SSH 密钥"]} />}
            {!globalSearch() && !formOpen() && selected() === 2 && <CategoryPage categories={["身份证", "护照", "驾照", "自定义证件"]} />}
            {!globalSearch() && !formOpen() && selected() === 3 && <CategoryPage categories={["银行卡", "金融账户", "电子钱包", "证券账户", "订阅"]} afterDetail={<ReminderCard />} />}
            {!globalSearch() && selected() === 4 && <ReminderSettings />}
            <View style={{ height: 16 }} />
          </View>
        </Scroll>
      </View>
      {nav}
    </View>
  );
}

mount(App);
