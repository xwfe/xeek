import { mount, signal, Text, View, type ViewRef } from "nsh";
import { EntryDetail } from "./EntryDetail";
import { Button } from "./ui";

function App() {
  const shown = signal(false);
  const outside = signal(false);
  const closes = signal(0);
  const escapes = signal(0);
  let root: ViewRef;
  return <View testID="outside-detail" ref={node => { root = node; }} focusable captureKeys={["escape"]}
    onFocus={() => outside.set(true)} onBlur={() => outside.set(false)}
    onKeyDown={event => { if (event.key === "Escape") escapes.set(escapes() + 1); }}>
    <Button testID="open-detail" label="打开详情" onPress={() => { shown.set(true); root.focus(); }} />
    <Text>{outside() ? "焦点：详情外" : "焦点：其他"}</Text>
    <Text>{`返回次数：${closes()}`}</Text>
    <Text>{`外部 Escape：${escapes()}`}</Text>
    {shown() && <EntryDetail entry={{ id: "synthetic-entry", title: "合成条目" }} values={{}} pending={{}} errors={{}}
      shown={false} message="" focusBack={() => {}} back={() => { closes.set(closes() + 1); shown.set(false); }}
      lock={() => {}} read={() => {}} toggle={() => {}} copy={() => {}} />}
  </View>;
}

mount(App);
