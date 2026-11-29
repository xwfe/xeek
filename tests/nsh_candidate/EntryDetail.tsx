import { Text, View, type ViewRef } from "nsh";
import { palette } from "./theme";
import { Button, Card, Row } from "./ui";

export const detailFields = [
  { key: "UserName", label: "用户名 / 邮箱", action: "读取用户名" },
  { key: "Password", label: "密码", action: "显示密码" },
  { key: "URL", label: "网站", action: "读取网站" },
  { key: "Notes", label: "备注", action: "读取备注" },
];

export function EntryDetail(props: {
  entry: { id: string; title: string }; values: Record<string, string>; pending: Record<string, boolean>;
  shown: boolean; message: string; columns?: boolean; heading: (node: ViewRef) => void;
  back: () => void; lock: () => void; read: (key: string) => void; toggle: () => void; copy: () => void;
}) {
  const title = () => props.entry.title.trim() || "（无标题）";
  return <View testID="entry-detail" accessibilityLabel="条目详情" captureKeys={["escape"]} onKeyDown={event => { if (event.key === "Escape") props.back(); }} style={{ gap: 12 }}>
    <Row>
      <Button testID="detail-back" label={props.columns ? "关闭详情" : "返回列表"} kind="ghost" onPress={props.back} />
      <View style={{ flex: 1 }} />
      <Button testID="detail-lock" label="锁库" kind="ghost" onPress={props.lock} />
    </Row>
    <Card>
      <Row>
        <View style={{ width: 44, height: 44, borderRadius: 12, alignItems: "center", justifyContent: "center", backgroundColor: palette().soft }}>
          <Text accessibilityElementsHidden style={{ fontSize: 22, color: palette().accent }}>{props.entry.title.trim().slice(0, 1) || "无"}</Text>
        </View>
        <View style={{ flex: 1, gap: 4 }}>
          <View ref={props.heading} testID="detail-heading" role="header" focusable accessibilityLabel={`条目详情：${title()}`}
            focusStyle={{ borderColor: palette().accent }} style={{ borderWidth: 2, borderColor: "transparent", borderRadius: 6, padding: 2 }}>
            <Text style={{ fontSize: 24, fontWeight: "700", color: palette().text }}>{title()}</Text>
          </View>
          <Text style={{ fontSize: 12, color: palette().muted }}>合成条目 · 按需读取</Text>
        </View>
      </Row>
      <Text style={{ fontSize: 13, fontWeight: "600", color: palette().muted }}>登录信息</Text>
      {detailFields.map(field => <View style={{ gap: 8, paddingVertical: 12, borderTopWidth: 1, borderColor: palette().line }}>
        <Text style={{ fontSize: 13, color: palette().muted }}>{field.label}</Text>
        <Text testID={`detail-value-${field.key}`} accessibilityElementsHidden={field.key === "Password"}
          style={{ fontSize: 16, color: palette().text }}>{field.key === "Password" && !props.shown ? "•••• •••• ••••"
            : field.key in props.values ? props.values[field.key] || "（空值）" : "尚未读取"}</Text>
        <Row>
          <Button testID={`detail-read-${field.key}`} label={field.key === "Password" && props.shown ? "隐藏密码" : field.action}
            kind="ghost" onPress={() => field.key === "Password" ? props.toggle() : props.read(field.key)} />
          {field.key === "Password" && <Button testID="detail-copy" label="复制密码" kind="ghost" onPress={props.copy} />}
        </Row>
        {props.pending[field.key] && <Text style={{ fontSize: 12, color: palette().muted }}>读取中</Text>}
      </View>)}
      <Text testID="detail-message" style={{ fontSize: 13, color: palette().accent }}>{props.message}</Text>
      <Text style={{ fontSize: 12, color: palette().muted }}>复制仅使用实验私有剪贴板，未写入系统剪贴板。其他字段复制与网站打开未接入。</Text>
      <Text style={{ fontSize: 13, color: palette().muted }}>编辑与生成 · 未接入　自动填充 · 未接入</Text>
    </Card>
    <Card title="关联验证">
      <Text style={{ fontSize: 14, color: palette().muted }}>动态口令 · 未接入</Text>
      <Text style={{ fontSize: 14, color: palette().muted }}>通行密钥 · 未接入</Text>
      <Text style={{ fontSize: 14, color: palette().muted }}>恢复码 · 未接入</Text>
    </Card>
    <Card title="附件与提醒">
      <Text style={{ fontSize: 14, color: palette().muted }}>附件 · 未接入</Text>
      <Text style={{ fontSize: 14, color: palette().muted }}>管理资料提醒 · 未接入</Text>
      <Text style={{ fontSize: 12, color: palette().muted }}>历史记录 · 未接入</Text>
    </Card>
  </View>;
}
