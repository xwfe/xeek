import { host, mount, nativeComponent, signal, Text, View } from "nsh";
import { Input as InputBox } from "nsh/base";

const NativeEditor = nativeComponent("keex.repro.editor", {});

function App() {
  const variant = host.params.variant;
  const value = signal("");
  const noLabel = ["no-label", "hint-label", "external-text", "native"].includes(variant);
  const rootAccessible = variant === "root-no" ? false : variant === "root-yes" ? true : undefined;
  const inputAccessible = variant === "input-no" ? false : variant === "input-yes" ? true : undefined;
  const input = () => variant === "native" ? (
    <NativeEditor testID="native-editor" style={{ minHeight: 56 }} />
  ) : (
    <InputBox
      testID="talkback-input"
      accessibilityLabel={noLabel ? undefined : "用户名"}
      accessible={inputAccessible}
      placeholder={variant === "hint-label" ? "用户名" : "合成输入"}
      value={value()}
      onChange={({ value: next }) => value.set(next)}
      style={{ minHeight: 56, padding: 12 }}
    />
  );
  return (
    <View testID="fixture-root" accessible={rootAccessible} style={{ flex: 1, padding: 32, paddingTop: 80 }}>
      {variant === "external-text" ? <Text testID="external-name">用户名</Text> : null}
      {variant === "bounded" ? (
        <View testID="bounded-parent" style={{ width: 280, height: 100 }}>{input()}</View>
      ) : input()}
    </View>
  );
}

mount(App);
