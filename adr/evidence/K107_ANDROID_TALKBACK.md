# K107：Android InputBox 的 TalkBack 双停靠

日期：2026-12-01。状态 **TODO**，依赖 **NSH InputBox 语义映射**。K091 继续保持 **DOING**。本次只登记问题和准备材料，不修改 NSH、不调整固定版本、不提交上游 issue，不批准生产写入或真实数据使用。

## 1. 已有证据与边界

来源为 [K091 Android 第 10 节](K091_ANDROID.md#10-中文组字大字体与-talkback-增量2026-12-01)，记录提交 `8ebd8289242cb5eb953861fa5c648568baee1aa5`。实测的是 keex 合成实验完整页面，而非下面单输入框片段。只有 Android API 35 x86_64 模拟器、调试密钥 APK 的结果；不代表真机、其他平台或完整读屏验收。

| 项 | 已测环境 |
| --- | --- |
| NSH | v0.6.1，固定提交 `2f51d8611677c8a6bbad937b39756e8d0cc45350` |
| 系统 | Android 15 / API 35，Google APIs x86_64，Pixel 6 配置，1080×2400 / 420 dpi |
| 读屏 | 镜像预装 TalkBack `15.0.0.639625893`，Google TTS `googletts.google-speech-apk_20240319.00_p0.617183227` |
| 语言与字号 | 系统英语区域，中文合成标签与英语角色提示混读；焦点实测时 font_scale=1.0 |
| APK | `dev.keex.nshcandidate`，NSH 默认 `AppActivity`，调试密钥签名 |

## 2. 单输入框最小复现候选

以下从现有 `VaultPanel.tsx` 的公开 `nsh/base` Input 用法抽取。局部别名 `InputBox` 表示这里要复现的 Android InputBox 包装结构；**不假定 `nsh` 模块另有同名 TSX 导出**。页面只有一个带名称的输入框，无密码库、网络或真实资料。

**片段尚未独立打包、运行，属于待验证的最小复现候选；不能把完整页面的结果写成这个片段已经复现。**

```tsx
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
```

复现步骤（待对最小片段独立执行）：

1. 在 NSH v0.6.1 固定提交的独立合成示例中，以此片段作为 `App.tsx`，不覆盖 keex 现有实验，不改变 NSH 源码/版本。按 [现有 Android 打包步骤](K091_ANDROID.md#4-打包-apk-并人工走流程) 准备 SDK 和 x86_64 模拟器，只启动一个实例；为独立示例使用独立应用 ID。
2. 安装该示例的调试 APK，启用镜像自带 TalkBack，确认 spoken service 已绑定。保持字号 1.0、默认语音设置，先收起软键盘。
3. 用触摸探索找到输入框，再右划、左划，数清容器名称和真正可编辑节点是否各停靠一次；同时录音，区分名称、角色、编辑提示和提示音。预期同一逻辑输入框只有一个带名称和编辑动作的停靠，不是完全禁止页面中的普通文本焦点。
4. 输入公开文本 `synthetic-user` 后重复；再清空并重复。后续修复验收另加 masked、中文真实组字、名称更新与 Tab，不把本轮未测组合写成通过。
5. 焦点录制完成后再做 `uiautomator dump`，保存树与原始截图/录音；dump 可能暂时抑制无障碍服务，不能穿插其中影响顺序。最小示例节点 ID 应是 `talkback-input`；下节的 `field` 来自原实测页。

现有模拟器基线可使用 [K091 的硬件触摸手势与录制命令](K091_ANDROID.md#复现与证据索引)。原实测中 `adb shell input swipe` 没推进 TalkBack 焦点，不计作有效遍历；使用模拟器硬件触摸像素坐标后才获得移动与自动滚动。单有 `dumpsys audio` 活动可能只是提示音，不能替代实际听读。

## 3. 已实测页面的关键树节点

以下摘自已登记的 `talkback-ui.xml`，只保留与问题有关的原始属性；无本机路径或秘密。它不是最小示例的运行输出。

```xml
<node resource-id="field" class="android.widget.FrameLayout"
      text="" content-desc="用户名" focusable="false"
      clickable="false" bounds="[81,1510][999,1625]">
  <node resource-id="" class="android.widget.EditText"
        text="读取后可编辑" content-desc="" focusable="true"
        clickable="true" long-clickable="true"
        bounds="[116,1512][965,1623]" />
</node>
```

`54-talkback-reader-00.png` 和 `54-talkback-reader-01.png` 分别显示该输入区域外层、内层的连续焦点框。树里 `focusable=false` 是键盘焦点属性，不足以证明 TalkBack 不会停靠容器。口令和搜索框也有相同包装结构，但这里不把它们各自的双停靠次数扩写成已独立测量。

已核对固定版上游结构：`crates/nsh-platform-android/java/com/longbridge/nsh/Mounter.java` 为 input 创建 `InputBox`；`InputBox.java` 是包含 `EditText` 的 `FrameLayout`；`A11y.apply()` 对有 label 的传入 view 设置 `IMPORTANT_FOR_ACCESSIBILITY_YES` 和 content description。**根因推测**是名称和可访问性暴露落在装饰容器，而编辑动作仍落在子 EditText；尚未通过最小示例、修复前后对照确定最终修复点。

## 4. 已登记证据哈希

沿用 K091 的仓库外证据归档约定：截图子目录 `android-shots/k091-accessibility-20261201/`，音视频/树子目录 `k091-accessibility/`。原始文件不入库；下面固定的是既有证据，不是本次新增运行。录音来自模拟器录屏的音轨，不将自动转写作为中文语音质量复核。

| 文件 | SHA-256 |
| --- | --- |
| `54-talkback-reader-00.png` | `448a0cce0db3d9ad62cce9e8bf34ea1ff2106feb6091bac9aa168dc7318e97b2` |
| `54-talkback-reader-01.png` | `7bac8a553acfbdd924318098b4df933e0fd02a3f58f5598d0a0600b7cb16fc27` |
| `61-talkback-settings.png` | `c228489443631454f45591707de8923d212639eca3ccede333fea5cc78fbba8d` |
| `talkback-reader-upper.webm` | `cc50a306a3f4b40109d9d5ecf38bb1795a588cc9080c8455c84fc00391075e06` |
| `talkback-reader-final.webm` | `7ce78c65e119f3d0db6f1bd1aeb2f381b608aca596008e705acf55a5754549b0` |
| `talkback-navigation.webm` | `e795fa650ec4f63bd376cb35f3fd2937a17303bb81587d8e29d7bccae37edabb` |
| `talkback-ui.xml` | `649c8e79ab44d90a546bfc6bc8013134b4e5851bdd327f7cfbea5751cba55b78` |

## 5. NSH 上游英文 issue 草稿

**草稿，未提交 / DRAFT — NOT FILED.** 以下英文为拟给上游的材料，不表示已经联系上游、开 issue 或承诺修复方案。

### Title

Android: a named InputBox exposes separate TalkBack stops for its container and editable child

### Environment

- NSH v0.6.1, pinned commit `2f51d8611677c8a6bbad937b39756e8d0cc45350`.
- Android 15 / API 35 Google APIs x86_64 emulator, Pixel 6 profile, 1080×2400 at 420 dpi.
- Preinstalled TalkBack 15.0.0.639625893 and Google TTS; English system locale with Chinese synthetic labels; font scale 1.0.
- Default NSH AppActivity, debug-key-signed APK. No physical-device result is claimed.

### Reproduction

The single-field TSX candidate in section 2 uses the public `Input` from `nsh/base`, locally aliased as `InputBox`. It has not yet been independently packaged or run. The observed reproduction is in a larger synthetic keex page using the same public Input API with `accessibilityLabel="用户名"` and a placeholder.

Enable TalkBack, navigate to that field using real touch exploration and next/previous gestures, and compare the focus rectangles with the accessibility hierarchy in section 3. We observed consecutive outer-container and inner-editor stops before reaching the following control. Capture the actual speech as well as screenshots; do not infer spoken feedback from node text or earcons alone. Repeat with empty and populated synthetic text. Run the standalone candidate before treating it as a confirmed minimal reproducer.

### Expected behavior

A logical editable field should provide one named editable TalkBack stop, exposing its current value/hint, editing actions, and masked state as appropriate. Its decorative container should not introduce an additional stop for the same field. Forward and reverse traversal should remain usable without removing the field name or editing capability.

### Actual behavior

The named FrameLayout container and its native EditText child are separate consecutive stops in the observed page. The container has `content-desc="用户名"`; the child EditText has an empty content description and exposes its placeholder. Other controls and the five navigation tabs remain reachable; that does not eliminate the duplicate-field stop. The attached-evidence candidates are identified by the SHA-256 values in section 4; no files have been submitted upstream.

### Suspected cause — not a validated fix

The pinned Android implementation creates an InputBox FrameLayout containing an EditText. The generic accessibility application path marks a view important for accessibility when it has a label and sets the content description on that view. The label may therefore make the container a TalkBack target while the native editable child remains exposed separately. The hierarchy and observed focus rectangles are consistent with this hypothesis; a standalone reproduction and a before/after native test are still needed.

### Possible fix directions

- Define a single semantic owner for the input: consider applying the accessible name and relevant semantics to the native EditText while leaving a purely decorative wrapper out of TalkBack traversal.
- Alternatively, investigate a correctly merged/delegated editable accessibility node without losing native input actions, selection, password semantics, or focus synchronization.
- Do not simply remove the label or hide the editable subtree. Verify empty/filled values, dynamic label updates, masked input, real Chinese IME composition, next/previous gestures, keyboard Tab traversal, and editable actions before selecting a fix.
- Check platform scope and compatibility explicitly; this report does not establish behavior on iOS, desktop, or Web.

No NSH changes have been made and this issue draft has not been filed.
