import { mount, signal, View } from "nsh";
import { Input as InputBox } from "nsh/base";

function App() {
  const value = signal("");
  return (
    <View style={{ flex: 1, padding: 32, paddingTop: 80 }}>
      <InputBox
        testID="talkback-input"
        accessibilityLabel="用户名"
        placeholder="合成输入"
        value={value()}
        onChange={({ value: next }) => value.set(next)}
        style={{ minHeight: 56, padding: 12 }}
      />
    </View>
  );
}

mount(App);
