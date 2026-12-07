# K107：Android InputBox 的 TalkBack 双停靠

日期：2026-12-01；2026-12-07 补独立最小示例实测。状态 **TODO**，依赖 **NSH InputBox 语义映射**。K091 继续保持 **DOING**。已复现名称与编辑节点分离，尚未修复；不修改 NSH、不调整固定版本、不提交上游 issue，不批准生产写入或真实数据使用。

## 1. 已有证据与边界

来源为 [K091 Android 第 10 节](K091_ANDROID.md#10-中文组字大字体与-talkback-增量2026-12-01)，记录提交 `8ebd8289242cb5eb953861fa5c648568baee1aa5`。实测的是 keex 合成实验完整页面，而非下面单输入框片段。只有 Android API 35 x86_64 模拟器、调试密钥 APK 的结果；不代表真机、其他平台或完整读屏验收。

| 项 | 已测环境 |
| --- | --- |
| NSH | v0.6.1，固定提交 `2f51d8611677c8a6bbad937b39756e8d0cc45350` |
| 系统 | Android 15 / API 35，Google APIs x86_64，Pixel 6 配置，1080×2400 / 420 dpi |
| 读屏 | 镜像预装 TalkBack `15.0.0.639625893`，Google TTS `googletts.google-speech-apk_20240319.00_p0.617183227` |
| 语言与字号 | 系统英语区域，中文合成标签与英语角色提示混读；焦点实测时 font_scale=1.0 |
| APK | `dev.keex.nshcandidate`，NSH 默认 `AppActivity`，调试密钥签名 |

## 2. 单输入框最小复现

以下从现有 `VaultPanel.tsx` 的公开 `nsh/base` Input 用法抽取。局部别名 `InputBox` 表示这里要复现的 Android InputBox 包装结构；**不假定 `nsh` 模块另有同名 TSX 导出**。页面只有一个带名称的输入框，无密码库、网络或真实资料。

以下片段已原样放入 [独立示例](../../tests/nsh_talkback_repro/App.tsx)，以独立应用 ID 打包运行。结果见第 6 节；它与第 3–4 节的历史完整页面证据分开记录。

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

复现步骤（本轮执行范围见第 6 节）：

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

已核对固定版上游结构：`crates/nsh-platform-android/java/com/longbridge/nsh/Mounter.java` 为 input 创建 `InputBox`；`InputBox.java` 是包含 `EditText` 的 `FrameLayout`；`A11y.apply()` 对有 label 的传入 view 设置 `IMPORTANT_FOR_ACCESSIBILITY_YES` 和 content description。名称与编辑语义的映射分离是修复候选；第 6 节的新日志表明，默认最小示例实际停靠的是全屏祖先与 EditText，不能仅凭本节的树和焦点框把停靠节点认定为 InputBox 包装层。第 7 节对照进一步区分默认祖先聚合与可迁移的包装层名称站；最终修复仍未实施或验证。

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

Android: an Input name is announced on a separate ancestor stop rather than its editable child

### Environment

- NSH v0.6.1, pinned commit `2f51d8611677c8a6bbad937b39756e8d0cc45350`.
- Android 15 / API 35 Google APIs x86_64 emulator, Pixel 6 profile, 1080×2400 at 420 dpi.
- Preinstalled TalkBack 15.0.0.639625893 and Google TTS; English system locale with Chinese synthetic labels; font scale 1.0.
- Default NSH AppActivity for section 6; a separate app-owned embedding Activity using the same pinned NshView for section 7, including a registered native EditText component. Debug-key-signed APKs, not physical-device results.

### Reproduction

The single-field TSX in section 2 uses the public `Input` from `nsh/base`, locally aliased as `InputBox`. It was independently packaged and run as `dev.keex.talkbackrepro`, with empty capabilities and no vault or custom Rust code. Section 6 records the standalone results; sections 3–4 retain the earlier larger-page evidence separately.

Enable TalkBack and navigate using next/previous gestures. Compare the focus rectangles, accessibility-event source nodes, and actual SpeechController utterances. Repeat with empty text and `synthetic-user`, hiding the keyboard and verifying the foreground package before traversing. Capture the hierarchy after the gesture sequence, not during it. Boundary gestures without a new focus event are not extra stops.

### Expected behavior

A logical editable field should provide one named editable TalkBack stop, exposing its current value/hint, editing actions, and masked state as appropriate. Its decorative container should not introduce an additional stop for the same field. Forward and reverse traversal should remain usable without removing the field name or editing capability.

### Actual behavior

The standalone example has two distinct stops: a full-screen focusable FrameLayout ancestor announces `用户名`; its editable descendant announces `合成输入. Edit box` when empty and `Editing. synthetic-user. Edit box. 合成输入` after editing. The editable node does not announce the field label `用户名`. Reverse traversal also separates the name from the editable node. A hardware double-tap activates the focused editor; native text input and deletion work. TTS speak calls and completion callbacks accompany these utterances; raw audio is retained.

The labelled `talkback-input` wrapper is present in the hierarchy, but it was not the name-focus source in the default configuration. Section 7 identifies that ancestor as NshView. Removing the wrapper label removes the ancestor name stop; moving the input into a bounded parent does not. External Text is also aggregated by this ancestor. Making the wrapper explicitly accessible moves the name stop onto the wrapper; making the TSX root accessible moves it onto that root. Both still have two stops. Disabling focusability or accessibility importance on the actual NshView through inherited public Android View methods moves the name stop onto the InputBox wrapper rather than resolving it. The focusability control also initially opens the IME. Nothing has been submitted upstream.

### Isolated ownership — not a validated fix

The pinned Android implementation applies the input label to the InputBox FrameLayout, not its EditText. A11y.apply sets screenReaderFocusable only for explicit accessible=true, while NshView is keyboard-focusable by default. The default name owner is the aggregating NshView; controls show that suppressing this ancestor merely exposes the separately labelled wrapper. Thus this is not just an extra root-focus flag: the input label remains separate from the editable semantic owner. A native EditText+hint in the same host has one named editable stop, as does InputBox with only the name as placeholder, empty and filled. These controls narrow the repair boundary but are not a before/after NSH fix or independent-label API validation.

### Possible fix directions

- Define a single semantic owner for the input: consider applying the accessible name and relevant semantics to the native EditText while leaving a purely decorative wrapper out of TalkBack traversal.
- Alternatively, investigate a correctly merged/delegated editable accessibility node without losing native input actions, selection, password semantics, or focus synchronization.
- Audit ancestor aggregation and NshView's keyboard-focus fallback as well. Do not blindly remove keyboard focusability to suppress a TalkBack stop.
- Do not simply remove the label or hide the editable subtree. Verify empty/filled values, dynamic label updates, masked input, real Chinese IME composition, next/previous gestures, keyboard Tab traversal, and editable actions before selecting a fix.
- Check platform scope and compatibility explicitly; this report does not establish behavior on iOS, desktop, or Web.

No NSH changes have been made and this issue draft has not been filed.

## 6. 2026-12-07：独立最小示例实测

### 输入与执行

- 基线 `origin/main=3909cf4788a950e7d349364dc3dafd65ebe9f77c`；[App.tsx](../../tests/nsh_talkback_repro/App.tsx) 与第 2 节片段一致，[nsh.json](../../tests/nsh_talkback_repro/nsh.json) 使用独立 ID `dev.keex.talkbackrepro`、空 capabilities，无自定义 Rust、密码库或网络输入。
- NSH 源码 HEAD 与 CLI 均核对为固定 `2f51d8611677c8a6bbad937b39756e8d0cc45350` / `nsh 0.6.1 (2f51d86)`，上游工作树干净。只用已有 SDK/NDK 与唯一 `keex35`；系统、TalkBack 和 TTS 版本同第 1 节，字号 1.0。
- 从仓库根执行以下命令，实际通过。运行时构建 5m51s，x86_64 库构建 1m41s；调试密钥签名，非发行包。没有运行 `nsh test --target android`，未用该测试代替原生读屏检查；以后运行该命令仍须设置 `CARGO_PROFILE_DEV_DEBUG=0`。

```sh
. ~/android-env.sh
CARGO_PROFILE_DEV_DEBUG=0 "$HOME/nsh-k090/target/debug/nsh" package tests/nsh_talkback_repro --target android --abi x86_64 --run
```

```text
✓ packaged .nsh/out/K107 合成输入.apk (x86_64) (1.7s)
✓ launched dev.keex.talkbackrepro on emulator-5554 (617ms)
```

APK SHA-256：`9e85c97d8b1e7a7c237acf8e80780c1409a646b9ebddbff8a7d14a36ad33a58f`。打包完成后将生成输出移至仓库外证据目录的 `package-output/out/`；不提交 APK、运行时或生成缓存。磁盘约 15 GiB 降至 8 GiB，未删除其他 clone 的产物或两个既有缓存软链接。

### 结果：双停靠成立，直接停靠包装层的假设需修正

| 场景 | 名称停靠 | 编辑停靠 / 动作 |
| --- | --- | --- |
| 空值 | 全屏 FrameLayout 祖先朗读 `用户名` | EditText 朗读 `合成输入. Edit box`，继而提示 `Double-tap to edit text. Double-tap and hold to long press` |
| 有值，键盘已隐藏 | 左划从编辑框到祖先，朗读 `用户名`；右划返回编辑框 | 朗读 `Editing. synthetic-user. Edit box. 合成输入`；编辑节点本身仍没有 `用户名` |
| 编辑 / 清空 | 硬件触摸探索编辑框后，在框外双击可激活当前编辑停靠并打开 IME | 另通过原生 ASCII 输入写入 `synthetic-user`，截图与树核对值；原生删除键清空后重新显示占位 `合成输入`。不把 ASCII 注入计作中文 IME 或触摸键盘逐键验收 |

空值和有值均观察到 **2 个不同的语义停靠**，不是同一个有名称编辑节点：祖先的焦点框覆盖全屏，编辑框为 `[116,242][965,326]`。右划和左划均可到达这两类节点；边界处有不产生新焦点事件的手势，不计第三站。空值序列为启动祖先→右划编辑→右划边界→右划绕回祖先→左划边界→左划绕回编辑；有值序列从编辑开始，左划祖先→左划边界→右划编辑→右划边界。

**对原假设的反证：** 新树仍有 `talkback-input` FrameLayout（`content-desc=用户名`、范围 `[84,210][996,357]`），但焦点日志中的名称站是无 view ID、无 content description 的全屏 FrameLayout；编辑站的 EditText 未关联 `用户名` 标签。不能仅凭类名相同把全屏祖先写成 InputBox 包装层。名称被祖先聚合朗读，与编辑语义分离；不是包装层直接停靠已获证明。

固定源代码中，`Mounter.java:782` 创建 InputBox，`:1803` 对该 view 调用 `A11y.apply`；`InputBox.java:29、93` 分别为 FrameLayout 包装和原生 EditText；`A11y.java:67–78` 把名称和重要性设置在传入 view；`NshView.java:208–209` 保留根容器键盘焦点。本节当时未做去标签或根焦点开关对照，不能裁定唯一根因；**第 7 节已追加这些对照，根开关不能解决名称/编辑分离**。修复应审查原生编辑节点名称/角色/动作的单一归属及祖先聚合；不要删除名称、隐藏编辑能力或直接取消根键盘焦点来规避。仍需修复前后及 masked、动态名称、真实中文组字、Tab 的回归。

### 采集方法与限制

使用第 2 节引用的 `adb emu event mouse` 硬件像素手势，截图检查实际绿色焦点框；不是原生无障碍动作注入。`hardware-edit` 在编辑框 `(400,280)` 触摸探索后，在框外 `(500,800)` 硬件双击，前后截图与 IME 状态验证 TalkBack 激活，而非点击编辑框本身；`edit-final` 的 Android input 点按及 ASCII 输入/删除只计原生输入能力。树在手势序列结束后导出；它不能单独证明语音或焦点次数。

为获取实际语音文本，在合成模拟器上临时将 TalkBack `pref_log_level` 从默认 6 调为 2，未改变声音/语言设置。已确认 `FEEDBACK_SPOKEN` 绑定；logcat 中保存了 `Speaking fragment text=...`、同一 utterance 的 `Speak call ... returned 0` 和 `Received callback ... returned true`，并保留模拟器录屏音轨。不是将提示音或 AudioTrack 活动当作朗读通过。音轨较轻，文本结论以实际 SpeechController/TTS 回调为依据，未人工复核中文发音质量。结束后恢复原偏好、默认日志级别和非 root adbd，并确认 TalkBack 重新绑定。

采集反例保留但不计有效结果：最初切换日志时 force-stop 清空了服务登记，`empty-sequence` 没有绑定语音；补登记并确认绑定后才采集 `empty-bound`。`filled-hidden` 因额外一次返回退出示例而落在旧完整页面，不计最小示例结果；最终 `edit-final` / `filled-final` 明确核对前台包和 IME 隐藏。`edit-checked` 的采集标记被 shell 分号截断，也不计通过。

原始证据位于执行机 `~/k090-logs/k107-repro/`，不入库：`package.log`；`empty-bound.webm`、`filled-final.webm` 及各自 `-voice.wav`；`hardware-edit.webm` 及其前后截图、事件记录；下表截图/树/完整语音日志；`*-speech-focus.txt` 为从完整日志提取的便读副本；`clear-logcat.txt` 为删除动作记录。`capture.py` 留存本次硬件手势与等待 TTS 空闲的采集方法。

| 文件 | SHA-256 |
| --- | --- |
| `empty-bound-00-right.png`（编辑） | `177bcdf7de6e9c4c94c4c59c30c50da1055cd3f4a7bfde38491c01946a87ec48` |
| `empty-bound-02-right.png`（祖先） | `4bd6d56348273b3239f45126f43a56cb79a6096c88c3e0c0ed4dfeb8c7bd989b` |
| `filled-final-00-left.png`（祖先） | `6d00843ff5e7dedc1b337c48cee2828567331f7dba1219cee80f6e0d26e0a96e` |
| `filled-final-02-right.png`（编辑） | `da94ec38d8b234068aba1aad594f97c442bb4bad191982f7df2de4dbd8cdd227` |
| `empty-bound.xml` | `635a0cc8991b63595b715f4381cfed8884e55669be0b71ecfd1381edf72c0791` |
| `filled-final.xml` | `f91fd6e7f8b31a2772e73ea5f24b876d4cb0e2627972e916e8327a1af3f76e39` |
| `cleared.xml` | `14f9d48e1414a8570c8a6cf608b5de2d6eca1fc69cd984e3d1e555136eeb37d7` |
| `empty-bound-logcat.txt` | `1e3146923f2d68bbcee04d1eeec5aec1dbe9535af86e301f5c86ca1f31591cb3` |
| `filled-final-logcat.txt` | `bb539cd567011443d78046e3a25b2a0d6ef76f3d3474ef6d31d897ae0bc45c26` |
| `edit-final-logcat.txt` | `7e741de5945b0958599d70093a941b89ac303ace337a88ffae974168c075afc0` |
| `empty-bound-voice.wav` | `2e0b0244e61e91645f4b62a0cd9ce85c66252db0997dadedbd2d24dd03cf8e71` |
| `filled-final-voice.wav` | `6148e0c84e19c09851a66e47d4964ec01991c698faf611fed77041c7b9f420ec` |
| `hardware-edit-focused.png` | `924d057e82a76560e8980ce012d42e86b9f3395bf407a3cfcd9144aaf1720ad7` |
| `hardware-edit-ime.png` | `91ca2ae4b5587fd1759a8d927aa6458f3b88752e99856cc7735dc7731d8cc6b2` |
| `hardware-edit-events.log` | `f6f32be3a7f88e19d2f8c5a9c3cfc72425fda06bae01e0522b33c618d12c7d54` |

只完成最小复现与边界收窄，没有修复 NSH；K107 **TODO**、K091 **DOING** 不变。未验 masked、中文组字、Tab、动态名称、真机或其他平台；writer、真实数据、发行和独立安全复核门禁均未开放。

## 7. 2026-12-07：名称站隔离变体

### 同宿主输入与方法

使用 [Isolation.tsx](../../tests/nsh_talkback_repro/Isolation.tsx)、[IsolationActivity.java](../../tests/nsh_talkback_repro/IsolationActivity.java)、[独立 manifest](../../tests/nsh_talkback_repro/IsolationManifest.xml) 和 [打包脚本](../../tests/nsh_talkback_repro/build_isolation.py)，步骤见 [复跑说明](../../tests/nsh_talkback_repro/README.md)。独立调试包 `dev.keex.talkbackisolate` 只注册一个 app 自有原生 EditText 组件，使用公开 NshView 构造、setGrantedCapabilities、setParams、registerComponent、loadAssetBundle；不修改 NSH、无反射或内部字段操作。仍为固定 `2f51d861`、同一 keex35/API 35/420 dpi/字号 1.0，空 capabilities，无真实数据或新依赖。审查后宿主显式授予 `{}` 白名单；上表 apk 实测时宿主未设置授予（按 nsh.json 的空声明运行，授权集同为空），源码因此与已登记 apk 相差这一行，未重新实测。

每个空值变体启动后核对前台包、TalkBack bound、touch exploration 与键盘隐藏；右划 4 次、左划 4 次，每步等待语音空闲并截图，最后才导出 XML。按手势标记后的本包 AccessibilityFocused 事件统计不同语义节点，剔除启动窗口切换、应用标题和边界提示音，不把绕回同一节点计新站。Java 的只读 `K107_TREE` 日志补充 XML 未提供的 native class、importance mode、screenReaderFocusable 等属性；焦点事件与 native 节点按 class/bounds/ID 对照，不凭类名猜测。

先以宿主 v1 完成 A–J 及 C/J 有值；随后仅给 app 宿主增加 K/L 的公开 Android View 开关，并以宿主 v2 重跑 A 作同 APK 对照。TSX 的 root 是 Box，不是 NshView；K/L 是 NshView 继承的公开 `setFocusableInTouchMode/setFocusable/setImportantForAccessibility`，不是新增 NSH API，也不是默认 AppActivity 的 TSX 配置。固定 NSH Java runtime 与 native library 均未修改；v2 APK 中 `lib/x86_64/libnsh.so` 与原打包 APK 字节相同。

### 空值对照结果

下表左右数为两向各自不同停靠数。`E` 为内部 EditText，朗读 `合成输入. Edit box`；其后编辑提示为 `Double-tap to edit text. Double-tap and hold to long press`。`N/R/P` 名称站均朗读 `用户名`，实际属性见下一表。

| 变体 / intent variant | 唯一改动 | 右 / 左 | 名称站与各站朗读 |
| --- | --- | --- | --- |
| A `original` / `original-v2` | label=用户名，placeholder=合成输入 | 2 / 2 | N：用户名；E：合成输入. Edit box；v1/v2 相同 |
| B `no-label` | 移除 label | 1 / 1 | 无名称站，仅 E；用户名丢失，不能作为修复 |
| C `hint-label` | 无 label，placeholder=用户名 | 1 / 1 | 同一 E：用户名. Edit box |
| D `external-text` | 无 label，外部 Text=用户名 | 2 / 2 | N：用户名；E：合成输入. Edit box；不是 Text 自己停靠 |
| E `bounded` | 父容器固定 280×100 dp | 2 / 2 | N 仍全屏：用户名；E：合成输入. Edit box |
| F `root-no` | TSX 根 accessible=false | 2 / 2 | N：用户名；E：合成输入. Edit box |
| G `root-yes` | TSX 根 accessible=true | 2 / 2 | R：用户名；E：合成输入. Edit box |
| H `input-no` | InputBox accessible=false | 1 / 1 | 仅 E：合成输入. Edit box；名称仍在原始 wrapper 属性但被排除，不是合格修复 |
| I `input-yes` | InputBox accessible=true | 2 / 2 | P：用户名；E：合成输入. Edit box |
| J `native` | 同宿主 nativeComponent 内 EditText+hint=用户名 | 1 / 1 | 原生 EditText：用户名. Edit box |
| K `host-no-focus` | NshView 的 focusableInTouchMode/focusable=false | 2 / 2 | P：用户名；E：Editing. 合成输入. Edit box；首次自动打开 IME，隐藏后才遍历 |
| L `host-no-a11y` | NshView importantForAccessibility=NO | 2 / 2 | P：用户名；E：合成输入. Edit box |

### 名称来源与节点属性

坐标均为原始屏幕 px。`I` 是 `AccessibilityNodeInfo.isImportantForAccessibility()`；`mode` 是原生 View 的 AUTO=0、YES=1、NO=2；`S/F` 分别是 screenReaderFocusable / focusable。`null` 表示无值，并非朗读文字。hint 在空值时由 EditText 的无障碍 text 暴露，不能当作实际已输入内容。

| 名称节点代码 / 适用变体 | native class → 无障碍 class / ID | bounds | contentDescription / text | I / mode / S / F |
| --- | --- | --- | --- | --- |
| N / A、D、E、F | NshView → android.widget.FrameLayout / 无 ID | [0,0][1080,2400] | null / null，朗读来自后代 | true / 0 / false / true |
| R / G | Box → android.view.ViewGroup / fixture-root | [0,0][1080,2400] | null / null，朗读来自后代 | true / 1 / true / false |
| P / I | InputBox → android.widget.FrameLayout / talkback-input | [84,210][996,357] | 用户名 / null | true / 1 / true / false |
| P / K、L | 同上 | [84,210][996,357] | 用户名 / null | true / 1 / false / false |
| E / C | InputBox$1 → android.widget.EditText / 无 ID | [116,242][965,326] | null / 用户名 | true / 1 / false / true |
| 原生编辑站 / J | android.widget.EditText → 同名 / 无 ID | [84,210][996,357] | null / 用户名 | true / 1 / false / true |

B/H 没有名称站，编辑节点同普通 E，text 为 `合成输入`。A/D/E/F 的 wrapper label 仍是重要的普通节点（I=true/mode=1/S=false/F=false），但不是该配置的焦点事件源。D 的 TextBox `external-name` 范围 `[84,210][996,253]`、text=用户名、description=null、I=true/mode=0/S=false/F=false；其编辑站为 `[116,285][965,369]`。E 的 bounded-parent 范围 `[84,210][819,473]`，InputBox `[84,210][819,357]`，编辑站 `[116,242][788,326]`；均显著小于名称站。

F 的 TSX 根 I=false/mode=2，G 的 TSX 根 S=true；两者都不改变实际 NshView 的 F=true。H 的 InputBox 是 I=false/mode=2/S=false/F=false，虽仍有 description=用户名，编辑站不再读它。K 的实际 NshView 为 I=false/mode=0/S=false/F=false；L 为 I=false/mode=2/S=false/F=true。两者的包装层仍有名称且仍与 EditText 分离，故名称改在 P 停靠。

### 有值补充与证据质量

C/J 分别通过硬件触摸探索、框外双击打开 IME、原生 ASCII 输入 `synthetic-user`，隐藏键盘后右划 2 次、左划 2 次：均 **1 / 1** 站，朗读 `Editing. synthetic-user. Edit box. 用户名`，附长按/动作提示。XML 的真实 text=synthetic-user；不是将 placeholder 当值。这只支持“以名称作为 hint”的窄绕过，不代表独立 label+placeholder 同时保留。其余变体本轮只做空值隔离，原默认 AppActivity 有值证据仍独立见第 6 节。

15 组记录（12 个空值配置，其中 A 两版宿主复核，再加 2 组有值）中，手势标记后共 121 条 SpeechController utterance，均在完整日志中有同 ID 的 `Speak call ... returned 0` 与 `Received callback ... returned true`；不是仅凭 AudioTrack 或提示音。原录屏同时保留，但本轮 guest 有 `pcm_writei failed ... I/O error`，音轨电平低；检查已有 PulseAudio socket、服务与 sink 可用，未确定 guest 音频错误原因，不以这些音轨证明听感/中文发音质量，实际文本证据以 TTS 日志为准。

首轮曾误把 TalkBack 日志级别写成 int，触发 `ClassCastException: java.lang.Integer cannot be cast to java.lang.String`；无效片段保存在 `invalid-pref/`，不计结果。改为原生要求的 string 后确认 bound/touch exploration 才采集上述记录。结束恢复原偏好、默认日志级别和非 root adbd，再确认 spoken service bound、touchExplorationEnabled=true；恢复快照单独保存。

### 判断、修复边界与 app 侧绕过

后续 [K091 Android §11](K091_ANDROID.md#11-大字体与-talkback-联合切片2026-12-07) 的复杂页实测中，用户名名称站停在 `field` 包装层，内部 EditText 另占一站；修复时须同时回归该结构与本节默认全屏祖先名称站，不能只移除根焦点。

1. **默认名称站确定为 NshView 聚合，而非 InputBox 本身停靠。** A 的焦点事件来源和只读节点快照对应 NshView；去 label 的 B 消除名称站，D 在没有 InputBox label 时以外部 Text 再现祖先聚合，E 缩小包装层后名称仍全屏。故不是靠同类名或源码推测。
2. **根聚合不是唯一待修问题。** 固定源码 `A11y.java:67–78` 在有 label 时标重要、设 description，并于 :77 执行 `setScreenReaderFocusable(accessible == 1)`；默认 wrapper S=false，NshView 在 :208–209 默认 F=true。G/I 实测分别把语义站迁到明确的 root/wrapper；K/L 实际关闭 NshView 的焦点或重要性仍有两个停靠，只是名称落回 wrapper，反证“去掉根可聚焦即可修复”。K 还有初始 IME 副作用。
3. **优先修复边界是 InputBox 原生无障碍所有权及 Mounter/A11y 路由。** 让名称、值/hint、角色、编辑/选择动作、masked 状态由同一原生可编辑语义节点承载，装饰 wrapper 不另持有独立可朗读名称；同时回归 NshView 的键盘 fallback/祖先聚合，不盲删它的焦点。J 证明同宿主原生 EditText+hint 可单停靠，但并未实现或验证 NSH label 转发修复；最终实现与跨平台兼容仍待审查。
4. **公开 TSX 属性没有本轮已验的无损完整绕过。** 无 label 或 input accessible=false 丢名称；外部 Text、固定尺寸、root accessible=false/true、input accessible=true 都不解双停靠。C 的 placeholder=名称在空/有值保留名称与编辑站，可作合成实验的降级方案，但占用 placeholder，不满足独立 label/hint、动态名称或 masked 全套契约。J 需要自有 Android embedding host 注册组件，不是默认打包宿主中的纯 TSX 即插即用修复。K/L 即便允许宿主配置也不是修复。

没有修改 NSH、未提交 issue、未运行 Android 自动测试；masked、中文组字、Tab、动态名称、真机/其他平台、修复后回归与独立安全复核仍未验。K107 TODO、K091 DOING，生产 writer/真实数据/发行门禁不变。

### 归档与完整性

原始证据在执行机 `~/k090-logs/k107-isolation/`，全部仓库外保存：每个 variant 的 `-logcat.txt`、`.xml`、`.webm`、`-initial.png`、`-00-right.png` 至 `-07-left.png`；有值补充使用 `hint-label-filled` / `native-filled` 前缀、四步截图。`*-speech-focus.json` 与 `summary.json` 含逐事件朗读/焦点及完整节点属性；`matrix-0.png`、`matrix-1.png`、`matrix-root-filled.png` 是已目视复核的概览。`capture_isolation.py`、`filled.py`、`summarize.py`、`prior-capture.py` 保留实际手势、等待及提取方法，后者是第 6 节采集 helper 的快照。

| 文件 / 内容 | SHA-256 |
| --- | --- |
| `SHA256SUMS`（204 项有效证据/驱动/元数据的相对路径清单，不含偏好和无效采集） | `9f84f8c2d2c6476cea542ca269940ba8e11f3aff091a81fe25bdcc15400c4dda` |
| `summary.json`（15 组逐事件摘要） | `5bcb13b0f3012c35292da80a34f4b13f8583e4be9cd3f3a918521514bd72304f` |
| `host/isolation.apk`（A–J/CJ 有值） | `1588ef87f12ee50198c92bf7352f130068688fd208252c435c972ad003082624` |
| `host-v2/isolation.apk`（增加公开宿主根开关，复核 A/K/L） | `a9dc7d07ecb9524973c87727862a1a0b80b2c99250583dcde64dd9908e12312f` |
| 固定 NSH runtime `classes.jar` | `f7ae32f715633a35f5fdec83bf3b9e485ba0f45259fa58ee49b44dde1475e268` |
| 原包与宿主包相同的 `lib/x86_64/libnsh.so` | `f4ed9411b723ba53cd2b3f6dc3c62ad598e42ca2f7e93a5330addee30ed9532f` |
