import { keymap, Scroll, Text, View, type ViewRef } from "nsh";
import { Input } from "nsh/base";
import { Button, Card, fieldFocus, fieldStyle, Row } from "./ui";
import { palette } from "./theme";

export function GlobalSearch(props: {
  query: string; message: string; rows: { id: string; title: string }[]; offset: number; busy: boolean; unlocked: boolean;
  change: (text: string) => void; search: (offset: number) => void; close: () => void; escape: () => void; lock: () => void;
  open: (row: { id: string; title: string }) => void; rowRef: (id: string, node: ViewRef) => void; rowReady: (id: string) => void;
}) {
  keymap.bind("escape", props.escape, { when: "always" });
  return <View testID="global-search" style={{ flex: 1, minWidth: 0 }}>
    <Card>
      <Row>
        <Text role="header" style={{ flex: 1, fontSize: 20, fontWeight: "700", color: palette().text }}>全局搜索</Text>
        <Button testID="global-close" label="关闭" accessibilityLabel="关闭全局搜索" visibleFocus kind="ghost" onPress={props.close} />
      </Row>
      <Input testID="global-query" ref={node => { node.focus(); node.reveal({ vertical: "nearest", animated: false }); }} value={props.query} onChange={({ value }) => props.change(value)}
        onSubmit={() => props.search(0)} submitBehavior="submit" placeholder="搜索全部分类" accessibilityLabel="搜索全部分类的条目标题"
        autoCapitalize="none" autoCorrect={false} style={fieldStyle()} focusVisibleStyle={fieldFocus()} />
      <Row>
        <Button testID="global-submit" label={props.busy ? "搜索中" : "搜索"} disabled={!props.unlocked} visibleFocus kind="primary" grow onPress={() => props.search(0)} />
        <Button testID="global-lock" label="锁库" visibleFocus kind="ghost" onPress={props.lock} />
      </Row>
      <Text testID="global-message" style={{ fontSize: 13, color: palette().muted }}>{props.message}</Text>
      {props.rows.length > 0 && <Text testID="global-group" style={{ fontSize: 13, fontWeight: "600", color: palette().text }}>密码库条目</Text>}
      <Scroll testID="global-results" style={{ height: Math.min(props.rows.length, 6) * 64, borderRadius: 10, backgroundColor: palette().raised }}>
        {props.rows.map((row, index) => <View testID={`global-result-${index}`} role="button" focusable
          ref={node => props.rowRef(row.id, node)} onLayout={() => props.rowReady(row.id)} accessibilityLabel={`密码库条目：${row.title.trim() || "（无标题）"}，打开条目`}
          onPress={() => props.open(row)} focusVisibleStyle={{ borderColor: palette().accent }}
          style={{ minHeight: 64, gap: 4, padding: 10, borderWidth: 2, borderColor: "transparent", borderRadius: 8 }}>
          <Text style={{ fontSize: 16, color: palette().text }}>{row.title.trim() || "（无标题）"}</Text>
          <Text style={{ fontSize: 12, color: palette().muted }}>密码库条目 · 打开条目</Text>
        </View>)}
      </Scroll>
      <Row>
        {props.offset > 0 && <Button testID="global-previous" label="上一页" visibleFocus kind="ghost" onPress={() => props.search(Math.max(0, props.offset - 20))} />}
        {props.rows.length === 20 && <Button testID="global-next" label="下一页" visibleFocus kind="ghost" onPress={() => props.search(props.offset + 20)} />}
      </Row>
      <Text style={{ fontSize: 13, color: palette().muted }}>验证 · 未接入　证件 · 未接入　金融 · 未接入</Text>
      <Text style={{ fontSize: 12, color: palette().muted }}>仅搜索已解锁库的标题，不搜索密码值</Text>
    </Card>
  </View>;
}
