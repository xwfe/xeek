import { keymap, Text, View } from "nsh";
import { Input } from "nsh/base";
import { layout, palette } from "./theme";
import { Button, Card, fieldFocus, fieldStyle, Row } from "./ui";

type Field = { id: string; label: string; masked?: boolean; placeholder?: string };
const templates: { title: string; fields: Field[] }[] = [
  { title: "登录信息", fields: [
    { id: "title", label: "服务 / 条目名称" }, { id: "username", label: "用户名 / 邮箱" },
    { id: "password", label: "密码", masked: true }, { id: "url", label: "登录地址", placeholder: "https://example.invalid" },
  ] },
  { title: "动态口令", fields: [
    { id: "title", label: "条目名称" }, { id: "issuer", label: "发行方" },
    { id: "account", label: "关联账户" }, { id: "seed", label: "种子", masked: true },
  ] },
  { title: "证件", fields: [
    { id: "title", label: "条目名称" }, { id: "kind", label: "证件类型" },
    { id: "number", label: "证件号码", masked: true },
    { id: "issued", label: "签发日期", masked: true, placeholder: "YYYY-MM-DD" },
    { id: "expires", label: "有效日期", masked: true, placeholder: "YYYY-MM-DD" },
  ] },
  { title: "银行卡", fields: [
    { id: "title", label: "条目名称" }, { id: "institution", label: "金融机构" },
    { id: "holder", label: "持卡人", masked: true }, { id: "number", label: "完整卡号", masked: true },
    { id: "expires", label: "卡片到期月份", masked: true, placeholder: "YYYY-MM" }, { id: "region", label: "发卡地区" },
  ] },
];

export function TemplateForm(props: {
  template: number; values: Record<string, string>; change: (id: string, value: string) => void;
  clear: () => void; close: () => void; lock: () => void;
}) {
  const template = templates[props.template];
  keymap.bind("escape", props.close, { when: "always" });
  return <View testID="template-form" style={{ width: "100%", maxWidth: 900, gap: 12 }}>
    <Card>
      <Row>
        <Text role="header" style={{ flex: 1, fontSize: 20, fontWeight: "700", color: palette().text }}>新增{template.title}</Text>
        <Button testID="form-close" label="关闭" visibleFocus kind="ghost" onPress={props.close} />
        <Button testID="form-lock" label="锁库" visibleFocus kind="ghost" onPress={props.lock} />
      </Row>
      <Text style={{ fontSize: 12, color: palette().muted }}>模板预览 · 仅合成输入，不会保存</Text>
      <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 12 }}>
        {template.fields.map(field => <View style={{ width: layout().columns ? "48%" : "100%", flexGrow: layout().columns ? 1 : undefined, gap: 6 }}>
          <Row>
            <Text style={{ flex: 1, fontSize: 13, color: palette().muted }}>{field.label}</Text>
            {field.id === "password" && <Text style={{ fontSize: 12, color: palette().muted }}>生成器 · 未接入</Text>}
          </Row>
          <Input testID={`form-${field.id}`} masked={!!field.masked} value={props.values[field.id] ?? ""}
            ref={field.id === "title" ? node => { node.focus(); node.reveal({ vertical: "nearest", animated: false }); } : undefined}
            onChange={({ value }) => props.change(field.id, value)} accessibilityLabel={field.label}
            placeholder={field.placeholder ?? "仅输入合成内容"} autoCapitalize="none" autoCorrect={false}
            style={fieldStyle()} focusVisibleStyle={fieldFocus()} />
        </View>)}
      </View>
      {props.template === 1 && <Text style={{ fontSize: 12, color: palette().muted }}>动态口令计算与二维码导入 · 未接入</Text>}
      {props.template === 2 && <Text style={{ fontSize: 12, color: palette().muted }}>附件 · 未接入</Text>}
      <Row>
        <Button testID="form-clear" label="清空" visibleFocus kind="ghost" onPress={props.clear} />
        <View style={{ flex: 1 }} />
        <Text style={{ fontSize: 12, color: palette().muted }}>未接入</Text>
        <Button testID="form-save" label="保存" visibleFocus kind="primary" disabled onPress={() => {}} />
      </Row>
    </Card>
  </View>;
}
