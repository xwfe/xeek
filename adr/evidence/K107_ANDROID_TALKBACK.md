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

已核对固定版上游结构：`crates/nsh-platform-android/java/com/longbridge/nsh/Mounter.java` 为 input 创建 `InputBox`；`InputBox.java` 是包含 `EditText` 的 `FrameLayout`；`A11y.apply()` 对有 label 的传入 view 设置 `IMPORTANT_FOR_ACCESSIBILITY_YES` 和 content description。名称与编辑语义的映射分离是修复候选；第 6 节的新日志表明，最小示例实际停靠的是全屏祖先与 EditText，不能仅凭本节的树和焦点框把停靠节点认定为 InputBox 包装层。最终修复点尚未通过对照实验确定。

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
- Default NSH AppActivity, debug-key-signed APK. No physical-device result is claimed.

### Reproduction

The single-field TSX in section 2 uses the public `Input` from `nsh/base`, locally aliased as `InputBox`. It was independently packaged and run as `dev.keex.talkbackrepro`, with empty capabilities and no vault or custom Rust code. Section 6 records the standalone results; sections 3–4 retain the earlier larger-page evidence separately.

Enable TalkBack and navigate using next/previous gestures. Compare the focus rectangles, accessibility-event source nodes, and actual SpeechController utterances. Repeat with empty text and `synthetic-user`, hiding the keyboard and verifying the foreground package before traversing. Capture the hierarchy after the gesture sequence, not during it. Boundary gestures without a new focus event are not extra stops.

### Expected behavior

A logical editable field should provide one named editable TalkBack stop, exposing its current value/hint, editing actions, and masked state as appropriate. Its decorative container should not introduce an additional stop for the same field. Forward and reverse traversal should remain usable without removing the field name or editing capability.

### Actual behavior

The standalone example has two distinct stops: a full-screen focusable FrameLayout ancestor announces `用户名`; its editable descendant announces `合成输入. Edit box` when empty and `Editing. synthetic-user. Edit box. 合成输入` after editing. The editable node does not announce the field label `用户名`. Reverse traversal also separates the name from the editable node. A hardware double-tap activates the focused editor; native text input and deletion work. TTS speak calls and completion callbacks accompany these utterances; raw audio is retained.

The labelled `talkback-input` wrapper is present in the hierarchy, but it was not the focus-event source in this standalone run. The observed ancestor has no view ID or content description and a full-screen rectangle. This refines the earlier wrapper-stop hypothesis rather than proving that the wrapper itself receives focus. Section 6 identifies the new evidence hashes; nothing has been submitted upstream.

### Suspected cause — not a validated fix

The pinned Android implementation applies the input label to the InputBox FrameLayout, not its EditText. Separately, NshView is a focusable FrameLayout used as the keyboard-focus fallback. The observed full-screen ancestor stop is consistent with ancestor aggregation of the wrapper label. No label-removal or root-focusability control was run, so the precise contribution of each path remains unverified. A before/after native test is still required; changing only InputBox may not remove the extra ancestor stop.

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

固定源代码中，`Mounter.java:782` 创建 InputBox，`:1803` 对该 view 调用 `A11y.apply`；`InputBox.java:29、93` 分别为 FrameLayout 包装和原生 EditText；`A11y.java:67–78` 把名称和重要性设置在传入 view；`NshView.java:208–209` 保留根容器键盘焦点。这些是可达的映射/祖先聚合候选路径，**未做去标签或根焦点开关对照，尚不能裁定唯一根因**。修复应审查原生编辑节点名称/角色/动作的单一归属及祖先聚合；不要删除名称、隐藏编辑能力或直接取消根键盘焦点来规避。仍需修复前后及 masked、动态名称、真实中文组字、Tab 的回归。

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
