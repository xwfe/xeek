import { Canvas, colorScheme, Path2D, setAccessibilityFocus, signal, Text, View, type ViewRef } from "nsh";
import { layout, palette } from "./theme";
import { Row, SettingsPage } from "./ui";

const reminderColors = () => colorScheme() === "dark"
  ? { accent: "#8bbaff", tint: "#253950" }
  : { accent: "#2369c9", tint: "#e6efff" };

function ReminderAction(props: { testID: string; label: string; expanded?: boolean; onPress: () => void }) {
  return <View testID={props.testID} role="button" focusable accessibilityLabel={props.label}
    accessibilityState={{ expanded: props.expanded }} onPress={props.onPress}
    focusVisibleStyle={{ borderColor: reminderColors().accent }} style={{ minHeight: 44, paddingHorizontal: 12,
      borderWidth: 2, borderColor: "transparent", borderRadius: 12, justifyContent: "center", alignItems: "center", backgroundColor: reminderColors().tint }}>
    <Text style={{ fontSize: 14, fontWeight: "600", color: reminderColors().accent }}>{props.label}</Text>
  </View>;
}

export function ReminderCard() {
  const preview = signal(false);
  return <View testID="reminder-card"
    style={{ minWidth: 0, gap: 12, padding: 18, borderRadius: 22, borderWidth: 1, borderColor: palette().line, backgroundColor: palette().surface }}>
    <Row>
      <View accessibilityElementsHidden style={{ width: 24, height: 24 }}>
        <Canvas style={{ width: 24, height: 24, pointerEvents: "none" }} draw={cx => {
          cx.strokeStyle = reminderColors().accent; cx.lineWidth = 1.75; cx.lineCap = "round"; cx.lineJoin = "round";
          cx.stroke(new Path2D("M6 10a6 6 0 0 1 12 0v5l2 2H4l2-2ZM10 21h4"));
        }} />
      </View>
      <Text role="header" style={{ flex: 1, fontSize: 19, fontWeight: "700", color: palette().text }}>提醒预览</Text>
      <Text style={{ fontSize: 12, color: reminderColors().accent, backgroundColor: reminderColors().tint, padding: 5, borderRadius: 8 }}>示例 · 未接入</Text>
    </Row>
    <Text style={{ fontSize: 18, fontWeight: "600", color: palette().text }}>合成订阅续费</Text>
    <Text style={{ fontSize: 13, color: palette().muted }}>示例时间：2026-12-20 09:00</Text>
    <Text style={{ fontSize: 13, color: palette().muted }}>时区示例：Asia/Shanghai</Text>
    <Text style={{ fontSize: 13, color: palette().muted }}>周期示例：每月 · 提前 7 天</Text>
    <ReminderAction testID="reminder-preview-toggle" label={preview() ? "收起通知文案" : "查看通知文案示例"} expanded={preview()} onPress={() => preview.set(!preview())} />
    {preview() && <View testID="reminder-notification-preview" style={{ gap: 6, padding: 12, borderRadius: 12, backgroundColor: reminderColors().tint }}>
      <Text style={{ fontSize: 12, color: reminderColors().accent }}>通知文案示例 · 未发送</Text>
      <Text style={{ fontSize: 14, color: palette().text }}>你有一项 keex 维护事项待处理。</Text>
    </View>}
    <Text style={{ fontSize: 12, color: palette().muted }}>规则与存储未接入；只展示，不保存、不通知。</Text>
  </View>;
}

export function ReminderSettings() {
  const opened = signal(false);
  let returning = false;
  function back() { returning = true; opened.set(false); }
  function entryRef(node: ViewRef) {
    if (returning) { returning = false; node.focus(); setAccessibilityFocus(node); }
  }
  return <View style={{ gap: 12 }}>
    {opened() ? <View testID="reminder-center" captureKeys={["escape"]} onKeyDown={event => { if (event.key === "Escape") back(); }} style={{ gap: 16 }}>
      <Row>
        <ReminderAction testID="reminder-back" label="返回设置" onPress={back} />
        <View testID="reminder-heading" role="header" focusable accessibilityLabel="提醒中心，示例，未接入"
          ref={node => { node.focus(); node.reveal({ vertical: "nearest", animated: false }); setAccessibilityFocus(node); }}
          focusVisibleStyle={{ borderColor: reminderColors().accent }} style={{ flex: 1, padding: 2, borderRadius: 6, borderWidth: 1, borderColor: "transparent" }}>
          <Text style={{ fontSize: 22, fontWeight: "700", color: palette().text }}>提醒中心</Text>
        </View>
      </Row>
      <Text style={{ fontSize: 13, color: palette().muted }}>示例预览；规则、存储与通知渠道均未接入。</Text>
      <View style={{ width: "100%", maxWidth: layout().columns ? 640 : undefined }}><ReminderCard /></View>
    </View> : <SettingsPage reminderEntry={<View testID="reminder-center-open" ref={entryRef} role="button" focusable
      accessibilityLabel="打开提醒中心，示例，未接入" onPress={() => opened.set(true)}
      focusVisibleStyle={{ borderColor: reminderColors().accent }} style={{ minHeight: 64, paddingHorizontal: 8, borderWidth: 2, borderColor: "transparent", borderRadius: 12, flexDirection: "row", alignItems: "center", gap: 8 }}>
      <Text style={{ flex: 1, fontSize: 15, color: palette().text }}>提醒中心</Text>
      <Text style={{ fontSize: 12, color: reminderColors().accent }}>示例</Text>
      <Text style={{ fontSize: 12, color: palette().muted }}>未接入</Text>
    </View>} />}
  </View>;
}
