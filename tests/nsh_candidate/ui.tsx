import { Canvas, Path2D, signal, Text, View, type ViewRef } from "nsh";
import { layout, palette } from "./theme";

type Children = { children?: unknown };

const icons = [
  "M9 14 A5 5 0 1 1 13 10 L21 10 L21 14 L18 14 L18 17 L14 17 L12 14 Z",
  "M12 3 L20 6 L19 14 L12 21 L5 14 L4 6 Z M8 11 L11 14 L16 9",
  "M3 5 L21 5 L21 19 L3 19 Z M7 10 A2 2 0 1 0 11 10 A2 2 0 1 0 7 10 M6 16 L12 16 M15 10 L18 10 M15 14 L18 14",
  "M3 5 L21 5 L21 19 L3 19 Z M3 10 L21 10 M6 15 L10 15",
  "M4 6 L8 6 M12 6 L20 6 M4 12 L14 12 M18 12 L20 12 M4 18 L6 18 M10 18 L20 18 M8 4 L12 4 L12 8 L8 8 Z M14 10 L18 10 L18 14 L14 14 Z M6 16 L10 16 L10 20 L6 20 Z",
];

export function NavIcon(props: { index: number; tint: string }) {
  return <Canvas style={{ width: 22, height: 22, pointerEvents: "none" }} draw={(cx) => {
    cx.scale(22 / 24, 22 / 24);
    cx.strokeStyle = props.tint;
    cx.lineWidth = 1.7;
    cx.lineCap = "round";
    cx.lineJoin = "round";
    cx.stroke(new Path2D(icons[props.index]));
  }} />;
}

export function CategoryPage(props: { categories: string[]; afterDetail?: unknown }) {
  const selected = signal(0);
  return <View testID={layout().columns ? "category-columns" : "category-single"} style={{ flexDirection: layout().columns ? "row" : "column", gap: 20 }}>
    <View style={{ flex: layout().columns ? 1 : undefined, gap: 16 }}>
      <Text role="header" style={{ fontSize: 16, fontWeight: "600", color: palette().text }}>分类</Text>
      <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 8 }}>
        {props.categories.map((category, index) => <View testID={`category-${index}`} role="button" accessibilityLabel={category}
          accessibilityState={{ selected: selected() === index }} onPress={() => selected.set(index)}
          style={{ minHeight: 44, justifyContent: "center", paddingHorizontal: 14, borderRadius: 12, backgroundColor: selected() === index ? palette().soft : palette().surface, borderWidth: 1, borderColor: selected() === index ? palette().accent : palette().line }}>
          <Text style={{ fontSize: 14, color: selected() === index ? palette().accent : palette().muted }}>{category}</Text>
        </View>)}
      </View>
    </View>
    <View style={{ flex: layout().columns ? 1 : undefined, minWidth: 0, gap: 12 }}>
      <Card>
        <View style={{ minHeight: 170, alignItems: "center", justifyContent: "center", gap: 10 }}>
          <Text role="header" style={{ fontSize: 20, fontWeight: "600", color: palette().text }}>{props.categories[selected()]}</Text>
          <Text style={{ fontSize: 14, color: palette().muted }}>未接入</Text>
        </View>
      </Card>
      {props.afterDetail}
    </View>
  </View>;
}

export function SettingsPage(props: { reminderEntry: unknown }) {
  return <View testID={layout().columns ? "settings-columns" : "settings-single"} style={{ flexDirection: layout().columns ? "row" : "column", gap: 20 }}>
    {[
      { title: "密码库与服务", rows: ["密码库", "同步与备份", "提醒中心", "导入与导出"] },
      { title: "安全与偏好", rows: ["自动填充", "生物解锁", "安全检查", "外观与语言"] },
    ].map(group => <View style={{ flex: layout().columns ? 1 : undefined }}>
      <Card title={group.title}>
        {group.rows.map(label => label === "提醒中心" ? props.reminderEntry : <View style={{ minHeight: 64, flexDirection: "row", alignItems: "center", gap: 12, borderBottomWidth: 1, borderColor: palette().line }}>
          <View style={{ flex: 1 }}><Text style={{ fontSize: 15, color: palette().text }}>{label}</Text></View>
          <Text style={{ fontSize: 12, color: palette().muted }}>未接入</Text>
        </View>)}
      </Card>
    </View>)}
  </View>;
}

export function Card(props: Children & { title?: string }) {
  return (
    <View style={{ gap: 10, padding: 14, borderRadius: 14, borderWidth: 1, borderColor: palette().line, backgroundColor: palette().surface }}>
      {props.title && <Text role="header" style={{ fontSize: 13, fontWeight: "600", color: palette().muted }}>{props.title}</Text>}
      {props.children}
    </View>
  );
}

/** 主操作用强调色实心，其余用描边；触控高度 44。 */
export function Button(props: {
  testID: string; label: string; accessibilityLabel?: string; nodeRef?: (node: ViewRef) => void; visibleFocus?: boolean; disabled?: boolean; selected?: boolean; expanded?: boolean; onPress: () => void; kind?: "primary" | "ghost" | "quiet"; grow?: boolean;
}) {
  const primary = props.kind === "primary";
  const quiet = props.kind === "quiet";
  return (
    <View ref={props.nodeRef} testID={props.testID} role="button" focusable disabled={props.disabled} accessibilityState={{ disabled: !!props.disabled, selected: props.selected, expanded: props.expanded }} accessibilityLabel={props.accessibilityLabel ?? props.label} onPress={props.onPress}
      activeStyle={{ opacity: 0.6 }} focusStyle={props.visibleFocus ? undefined : { borderWidth: 2, borderColor: primary ? palette().accentText : palette().accent }} focusVisibleStyle={{ borderWidth: 2, borderColor: primary ? palette().accentText : palette().accent }} style={{
      opacity: props.disabled ? 0.5 : 1, flex: props.grow ? 1 : undefined, minHeight: quiet ? 36 : 44, paddingHorizontal: 14, borderRadius: 10,
      alignItems: "center", justifyContent: "center",
      borderWidth: primary || quiet ? 0 : 1, borderColor: palette().line,
      backgroundColor: primary ? palette().accent : props.selected ? palette().soft : quiet ? palette().raised : "transparent",
    }}>
      <Text style={{ fontSize: quiet ? 13 : 15, fontWeight: primary ? "600" : "500", color: primary ? palette().accentText : palette().text }}>{props.label}</Text>
    </View>
  );
}

export const fieldStyle = () => ({
  minHeight: 44, paddingHorizontal: 12, borderRadius: 10, borderWidth: 1, fontSize: 15,
  borderColor: palette().line, backgroundColor: palette().raised, color: palette().text,
  placeholderColor: palette().muted, caretColor: palette().accent,
});

export const fieldFocus = () => ({ borderColor: palette().accent });

export function Row(props: Children) {
  return <View style={{ flexDirection: "row", gap: 8, alignItems: "center" }}>{props.children}</View>;
}
