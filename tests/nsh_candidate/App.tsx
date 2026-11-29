import { mount, safeArea, Scroll, signal, Text, View } from "nsh";
import { layout, palette } from "./theme";
import { CategoryPage, NavIcon, SettingsPage } from "./ui";
import { VaultPanel } from "./VaultPanel";

const tabs = ["密码", "验证", "证件", "金融", "设置"];

function App() {
  const selected = signal(0);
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
        <View testID={`tab-${index}`} role="tab" accessibilityLabel={tab} accessibilityState={{ selected: selected() === index }} activeStyle={{ opacity: 0.6 }} onPress={() => selected.set(index)} style={{
          flex: layout().sidebar ? undefined : 1, minHeight: layout().sidebar ? 48 : 58, paddingHorizontal: layout().sidebar ? 12 : 0, borderRadius: 10,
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
        <View style={{ width: "100%", flexDirection: "row", alignItems: "center", gap: 10, paddingHorizontal: layout().inset, paddingVertical: 20 }}>
          {!layout().sidebar && <Text style={{ fontSize: 22, fontWeight: "700", color: palette().text }}>keex</Text>}
          <View style={{ flex: 1 }}>
            <Text role="header" style={{ fontSize: layout().sidebar ? 28 : 24, fontWeight: "700", color: palette().text }}>{tabs[selected()]}</Text>
          </View>
          <View style={{ paddingHorizontal: 10, paddingVertical: 4, borderRadius: 999, backgroundColor: palette().soft }}>
            <Text style={{ fontSize: 12, fontWeight: "500", color: palette().accent }}>L0 合成数据</Text>
          </View>
        </View>
        <Scroll style={{ flex: 1 }} keyboardDismissMode="on-drag" keyboardShouldPersistTaps="handled">
          <View style={{ width: "100%", gap: 12, paddingHorizontal: layout().inset, paddingBottom: "env(keyboard-inset-height)" }}>
            {selected() === 0 && <Text style={{ fontSize: 13, color: palette().muted }}>演示邮箱（合成）</Text>}
            {selected() === 0 && <VaultPanel columns={layout().columns} />}
            {selected() === 1 && <CategoryPage categories={["动态口令", "通行密钥", "恢复码", "SSH 密钥"]} />}
            {selected() === 2 && <CategoryPage categories={["身份证", "护照", "驾照", "自定义证件"]} />}
            {selected() === 3 && <CategoryPage categories={["银行卡", "金融账户", "电子钱包", "证券账户", "订阅"]} />}
            {selected() === 4 && <SettingsPage />}
            <View style={{ height: 16 }} />
          </View>
        </Scroll>
      </View>
      {nav}
    </View>
  );
}

mount(App);
