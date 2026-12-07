# K108 Android 键盘责任层隔离

日期：2026-12-07。任务状态见 [TASKS](../TASKS.md)；背景为 [K091 §14](K091_ANDROID.md#14-android-键盘导航切片2026-12-07)。§1–6 记录详情 Escape 隔离阶段，§7 追加导航/样本选择器焦点环修复；不改固定 NSH，不重写 K091 已冻结的证据和历史结论。

## 1. 范围与环境

- 从 `23939e3` 新建本地分支 `devin/1796618585-k108-keyboard-isolate`；失败测试提交为 `9d36720`，随后才修改详情实现。
- NSH 固定 `2f51d8611677c8a6bbad937b39756e8d0cc45350`，源码工作树未改；使用既有 CLI、Android SDK、keex35 / API 35 / x86_64。
- 手机为 1080×2400、420dpi（约 w411dp）；宽屏由 `wm size 1680x2560`、density 240 模拟 w1120dp。模拟器改尺寸，不是真平板；模拟器截图有物理画布缩放/黑边，窗口尺寸以配置和 XML 为准。
- 开始磁盘余量 6.0G，打包前约 4.9G；保留固定 debug/nsh 和两个既有缓存软链接，未装工具链、新建 AVD 或改 NSH。只有公开 L0 合成数据。
- 最终采用 `controlled-*` 实测：清空 enabled accessibility services 后关闭 TalkBack，保存每阶段服务转储；不是 TalkBack 联合验收。结束恢复原配置与绑定。

## 2. 先失败的 headless 回归

新增 [DetailEscape.test.tsx](../../tests/nsh_candidate/DetailEscape.test.tsx) 与专用 [DetailEscapeApp.tsx](../../tests/nsh_candidate/DetailEscapeApp.tsx)：挂载真实 EntryDetail，打开后显式把焦点交给详情外的祖先 View，而不是其后代；通过焦点事件显示“焦点：详情外”。它模拟的是焦点范围，不冒充 Android 原生焦点映射测试。

第一项断言 Escape 必须关闭详情；第二项检查关闭后的 Escape 回到外层、不重复调用返回，以及重新打开后绑定重新生效。测试仅由专用入口加载，不进入候选主入口。

```sh
. "$HOME/android-env.sh"
export CARGO_TARGET_DIR="$HOME/nsh-k090/target"
"$HOME/nsh-k090/target/debug/nsh" test tests/nsh_candidate/DetailEscape.test.tsx
```

修改 EntryDetail 前的实际输出（`headless-red-valid.log`）：

```text
✗ tests/nsh_candidate/DetailEscape.test.tsx › 详情 Escape 在焦点位于详情外时仍关闭详情 (383ms)
    expected true to be false
    at <anonymous> (tests/nsh_candidate/DetailEscape.test.tsx:9:45)
✗ tests/nsh_candidate/DetailEscape.test.tsx › 详情 Escape 绑定关闭后释放且重新打开不重复触发 (335ms)
    expected true to be false
    at <anonymous> (tests/nsh_candidate/DetailEscape.test.tsx:17:45)
error 2 tests: 0 passed, 2 failed (1.1s)
```

失败时屏幕仍含“焦点：详情外”“返回次数：0”“外部 Escape：1”和详情内容，说明 Escape 到了外层，但详情没有关闭。

## 3. 最小 TSX 修复与生命周期

[EntryDetail.tsx](../../tests/nsh_candidate/EntryDetail.tsx) 删除详情 View 自身的 `captureKeys` / `onKeyDown`，沿用 GlobalSearch / TemplateForm 的 `keymap.bind("escape", props.back, { when: "always" })`。

固定 NSH 的 `crates/nsh-js/src/keymap.rs` 在 `bind` 中调用 `undo_with_owner`，有组件 owner 时通过 `on_cleanup` 注册解绑；不是永久的模块级绑定。上述第二个测试以关闭后的外层 Escape 计数、返回次数不增加，以及重开后只返回一次验证释放与重新注册，不额外叠加另一套解绑逻辑。

固定 NSH keymap 对同一按键按“最新且可触发绑定优先”叠栈派发。补充 1280dp 宽屏搜索用例：全局搜索打开详情后，第一次 Escape 只关闭详情且搜索仍在，第二次才关闭搜索；不以两个 always 绑定并存推断一次会关闭两层。

同一环境执行目录门禁：

```sh
export CARGO_TARGET_DIR="$HOME/nsh-k090/target"
"$HOME/nsh-k090/target/debug/nsh" test tests/nsh_candidate
```

```text
✓ 71 tests: 71 passed, 0 failed (1m 53s)
```

这是目录内 Rust 与 headless 用例的总数，较原 69 项增加 2 项；不代表原生、视觉或完整键盘验收。空 capabilities 导致的 statusBar 拒绝告警为原有明确安全边界，未为消警扩大权限。

## 4. keex35 修复前后对照

以 `CARGO_PROFILE_DEV_DEBUG=0` 重新打包主入口，debug 签名 APK 保存在证据目录的 `apk/`；使用 `adb install -r` 安装，不是发行包。旧 APK SHA-256 为 `925c755c4267640c30212ff81fb27bf86aeed350377f82e679fdc1f7021a707d`，与 K091 的旧候选一致；新包见 SHA256SUMS。

```sh
. "$HOME/android-env.sh"
CARGO_PROFILE_DEV_DEBUG=0 "$HOME/nsh-k090/target/debug/nsh" package \
  "$PWD/tests/nsh_candidate" --target android --abi x86_64 \
  --out "$HOME/k090-logs/k108-keyboard-isolate/apk"
```

解锁只用公开合成口令；Tab 定位真实摘要按钮，ENTER 打开详情，随后发 `KEYCODE_ESCAPE`。关闭必须同时满足候选仍在前台、详情消失、摘要列表存在，不能仅凭找不到详情判成功。

| 实测 | Escape 前焦点 | 结果 |
| --- | --- | --- |
| 旧包，手机，详情外 | 空名全屏 FrameLayout | 不关闭详情 |
| 同一旧包，把焦点 Tab 到 `detail-back` | 详情内真实按钮 | Escape 关闭详情、返回列表 |
| 新包，手机 | 仍为空名全屏 FrameLayout | Escape 关闭详情、返回列表 |
| 新包，w1120dp | 仍为空名全屏 FrameLayout | Escape 关闭详情、返回列表 |

旧包“详情内”是反证对照：排除本轮 Android 完全不交付 Escape、大小写比较一律无效等解释。新包在不改变焦点落点的情况下关闭详情，与 headless 范围回归共同支持 **TSX 局部 Escape 作用域存在缺口，可用 always keymap 修复**；不把所有历史失败都归为唯一根因。

两档新包打开详情后的 focused 节点均为 `android.widget.FrameLayout`，空 resource-id、text 和 content-desc，最近有 ID 的祖先是 `android:id/content`；bounds 分别为 `[0,0][1080,2400]`、`[0,0][1680,2560]`。原生焦点问题未随 Escape 修复消失。

## 5. 其余三项责任层与未通过项

| 项目 | 本轮观察 | 分类与后续边界 |
| --- | --- | --- |
| 进入详情后的焦点落点 | 手机和宽屏仍落到空名全屏节点，而不是详情标题 | **未定**。VaultPanel 的 `focusHeading` 仍调用 `focus` / 无障碍焦点 / reveal；这些请求的原生执行时序和目标映射尚未插桩，不能仅凭树断定必须改 NSH |
| 可见焦点环 | 两档 `tab-1` 为 focused=true、selected=false，但截图无可辨焦点；手机无 IME 对照仍如此。相同 View 原语构成的搜索按钮聚焦时有绿色边框 | **TSX 可修范围（配置缺口已定位，修复效果未验）**。App 导航及 VaultPanel 样本项没有 focusStyle / focusVisibleStyle，而 ui.Button 配置了样式且原生正对照可见；本轮不补样式，也不推广为所有焦点问题均属 TSX |
| 手机 IME 遮挡 | 默认冷启动 Tab 路径未出现软键盘；另行点击输入框唤起预装 Gboard 并输入公开合成口令，键盘实际可见，但继续 Tab 到导航时键盘已隐藏，本轮未复现“遮挡已聚焦导航” | **未定／未复现**。探针在尚未挂载 EntryDetail 的锁库页进行，本次详情绑定不在该路径，不能把差异归功于 Escape 修复；尚未拆分输入法状态、TSX 滚动/键盘 inset 配置和 NSH 原生 reveal/窗口 inset 路由，不宣称已修复 |

导航无 IME 的焦点记录：手机 `tab-1` 为 `[216,2169][432,2321]`，宽屏为 `[18,314][281,386]`。本轮没有足够证据把剩余项直接定为“必须改固定 NSH”；后续应继续隔离而非先改依赖。

## 6. 证据、纠正与验收边界

证据目录：`~/k090-logs/k108-keyboard-isolate/`，最终 SHA256SUMS 包含 APK、树、原始截图、焦点 JSON、窗口配置、logcat、输入法/服务转储、驱动和门禁日志。

- `controlled-baseline-phone-*`：旧包详情外失败及详情内成功对照。
- `controlled-fixed-{phone,wide}-detail-{opened,escape}.*`：新包实际按键关闭与仍然落空的焦点。
- `controlled-fixed-{phone,wide}-nav-no-ime.*`、`*-button-focus-control.*`：不可见导航焦点与可见按钮焦点正对照。
- `controlled-ime-*`：显式唤起软键盘后的手机补充探针。
- `headless-red-valid.log`、`headless-green.log`、`package.log`、`controlled-native.log`、`finish.log`、`restoration.log`：实际命令记录。

早期 `headless-red.log` 是测试夹具误用 mount 参数造成的运行时错误，修正后才取得预期断言失败并提交。首轮设备脚本根据 IME 状态发 Back 后离开候选，却仅以详情消失判成功；该结果作废，后续取消这一步并要求候选/摘要仍存在。最初只写 accessibility 总开关并未清空已启用服务，TalkBack 实际仍绑定；只以最终显式停用后的 controlled 记录作主对照。这些原始失败均保留，不计产品通过。

原恢复脚本在绑定/触摸探索尚未就绪时立即断言失败；只补有限等待真实绑定/触摸探索的恢复确认，不重跑已通过的功能门禁。结束恢复原尺寸/密度、字号、输入法与子类型/启用列表、TalkBack 原启用值，偏好未改，另确认非 root adbd。

关键截图已目视复核，仅有合成数据：两档 `controlled-fixed-*-detail-escape.png` 返回列表、`*-nav-no-ime.png` 无可辨导航焦点、手机 `*-button-focus-control.png` 有绿色焦点边框，以及 `controlled-ime-{open,nav-focused}.png` 显示键盘从可见到隐藏。不是以页面加载或构建成功代替视觉检查。

其余提交门禁为 `python3.12 -B scripts/check.py`、`python3.12 -B tests/secret_scan/scan.py`（index）和三份变更文档链接检查；原始输出分别为 `check.log`、`index.json`、`doc-links.log`。另行 worktree 扫描不以 index 结果代替，既有缓存软链接限制单列记录。

K108 保持 **DOING**：已实际实现并验证 Escape，但其余焦点/IME 项、手机/宽屏完整键盘矩阵未完成，不能标 DONE。K091 既有行与历史 STATUS 不改，K091 DOING、K107 TODO 不变。未验真机、实体键盘、发行包、独立安全复核，也未重跑完整字段编辑/锁库原生流程或 Dart oracle；生产 writer 和真实库写入门禁保持关闭。

## 7. 导航与样本选择器可见焦点环（2026-12-07）

本节接续 §5 的 TSX 样式缺口；该历史表的“未改”是隔离阶段状态，不代表本节修复后的状态。先有预审补充独立提交 `0934ae0`：1280dp 搜索详情 Escape 分层关闭、测试索引与 keymap 叠栈说明，目录门禁 72/72；再有源码契约红测独立提交 `41d0de2`，最后才修改样式。

### 7.1 源码契约回归，不是运行时焦点样式断言

固定 NSH `app.viewStyle()` 仅暴露背景色及透明度，headless 不绘制截图。经确认采用 [focus_contract.rs](../../tests/nsh_candidate/rust/src/focus_contract.rs) 的**源码契约回归，不是运行时焦点样式断言**；真实焦点环可见性以 keex35 截图为准。

契约去除空白、定位目标 JSX 开标签，不绑定行号或排版：五导航共享模板与三个样本选择器均使用 `focusStyle` / `focusVisibleStyle` 的 `buttonFocus()`；搜索按钮所属 ui.Button 使用同一 helper，helper 保留既有 2dp 边框和 `palette().accent` / 主操作 `accentText` token。它不能证明原生焦点是否到达或边框是否画出。

完整初次红测为 `red.log`；预审插单完成后、独立提交红测前又按 Rust 契约过滤运行，记录为 `red-contract.log`：

```sh
. "$HOME/android-env.sh"
export CARGO_TARGET_DIR="$HOME/nsh-k090/target"
cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --lib focus_contract -- --nocapture
```

```text
testID={`tab-${index}`} 缺少共享 focusStyle
test focus_contract::导航源码契约回归_不是运行时焦点样式断言 ... FAILED
testID="sample-baseline" 缺少共享 focusStyle
test focus_contract::样本选择器源码契约回归_不是运行时焦点样式断言 ... FAILED
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 20 filtered out; finished in 0.00s
```

修复只将 ui.Button 原有边框对象提取为 `buttonFocus(primary)`，保持其 visibleFocus / 主操作语义，再给 App 导航及 VaultPanel 三个样本选择器增加共享 focus props；没有改顺序、激活事件、NSH、详情焦点或 IME 路由。完整目录运行 `nsh test tests/nsh_candidate`：

```text
✓ 74 tests: 74 passed, 0 failed (1m 56s)
```

### 7.2 keex35 手机 / w1120dp、亮暗色验证

开始余量 4.7G，打包前 4.6G；沿用 SDK、CLI 与模拟器，无需清缓存，两个软链接和 debug/nsh 保留。用 `CARGO_PROFILE_DEV_DEBUG=0` 重建、debug 签名并 `adb install -r`，APK SHA-256 为 `e3d48d63e36aef7c0f912dd5d1f898248057d7bfb70bf8746f1cd5c406cacbcf`。

证据：`~/k090-logs/k108-focus-ring/`。手机 1080×2400 / 420dpi，宽屏 1680×2560 / 240dpi（w1120dp）；模拟器改尺寸，不是真平板。临时明确停用 TalkBack 服务，以系统 night mode 分别测试亮/暗色；不是 TalkBack 联合验收。只显示合成实验锁库页面，没有输入真实数据或解锁其他库。

| 四组均执行 | 实际 focused owner | 目视结果 |
| --- | --- | --- |
| Tab 到导航，再手机 DPAD_RIGHT / 宽屏 DPAD_DOWN | tab-1 → tab-2 → tab-4（最后一步含两次方向键） | 环随焦点移动，能与已选中的 tab-0 区分；末端环完整 |
| Tab 到样本，再两次 DPAD_RIGHT | sample-baseline → sample-1000 → sample-10000 | 三项边框清楚，首尾圆角未裁切 |
| Tab 到搜索按钮正对照 | global-open | 使用相同绿色边框，亮色深绿、暗色浅绿；未见发白、大面积高亮或环遮字 |

28 张截图逐项裁剪形成 `focus-gallery.png`，已目视复核；对应原始 `{phone,wide}-{light,dark}-{nav-tab,nav-dpad,nav-edge,sample-tab,sample-dpad,sample-edge,search-control}.png`、XML、focused JSON、配置及压缩服务转储保留。宽屏原图存在模拟器物理画布黑边，画廊按实际显示区域与 XML 坐标映射裁剪，不重画边框。裁剪使用系统 Python 3.10 已有 Pillow；门禁仍用 Python 3.12，未安装依赖。

原生焦点断言全部通过，`native.log` 含 `NATIVE_FOCUS=PASS`。但首次结束核对报 `AssertionError: enabled_input_methods`，不把该命令退出码冒充全通过；独立恢复脚本读到的启用列表已与原值相同，仍显式恢复 IME/子类型/列表并复核，短暂不一致的原因未隔离。原日志与 `ime-before-restoration.json` 保留，没有为恢复确认重跑功能或视觉测试。

```text
RESTORE=PASS (1080x2400/420dpi; original font, IME/subtype/list, night mode; TalkBack bound/touch exploration; non-root adbd)
```

最终 SHA256SUMS 覆盖 APK、原图、画廊、树、服务/配置、logcat、脚本与门禁日志。K108 仍 **DOING**：本节只修导航及样本选择器焦点环；空名全屏详情焦点、IME 遮挡责任层及完整键盘验收未完成，不以焦点环通过抵扣。未验实体键盘、真机、发行包，生产 writer、真实库写入和独立复核门禁不变。
