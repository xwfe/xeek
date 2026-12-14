# K108 Android 键盘责任层隔离

日期：2026-12-07。任务状态见 [TASKS](../TASKS.md)；背景为 [K091 §14](K091_ANDROID.md#14-android-键盘导航切片2026-12-07)。§1–6 记录详情 Escape 隔离阶段，§7 追加导航/样本选择器焦点环修复，§8 追加详情命名焦点与关闭回焦；不改固定 NSH，不重写 K091 已冻结的证据和历史结论。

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

## 8. 详情命名焦点与关闭回焦（2026-12-07）

### 8.1 空名节点与卸载证据

本节证据：`~/k090-logs/k108-detail-focus/`。同一 keex35、手机 w411dp 与模拟 w1120dp；先在 `5dc71d0` APK 重采，再以固定 NSH、`CARGO_PROFILE_DEV_DEBUG=0` 打包修复版。磁盘前后约 4.5G；没有清缓存、新建 AVD、安装工具链、修改 NSH 或接触真实资料。模拟器改尺寸，不是真平板。

`baseline-{phone,wide}-{row,opened,closed}.xml` 与同名 `-top.txt.gz` 是 `uiautomator` 和 `dumpsys activity top` 的配对证据，不仅依据 accessibility class 猜节点：

- 打开前 focused owner 为 `summary-row-0`，原生焦点在 `com.longbridge.nsh.Box`；手机对象 `2a8e844`，宽屏 `c364ff3`。打开后，这两个对象分别从同一候选 Activity 的 View Hierarchy 消失。宽屏也有重新创建的左列表，不能因“列表仍看得见”就认为原焦点 View 未卸载。
- 打开后 XML 的 focused 节点为无 id/text/content-desc 的全屏 `android.widget.FrameLayout`；原生层级中 `.F......` 标志实际落在 `com.longbridge.nsh.NshView{f322361 ...}`，不是其内部 TSX `Box`。两档 bounds 分别为 `[0,0][1080,2400]`、`[0,0][1680,2560]`。Escape 关闭后，旧版仍由同一宿主持有键盘焦点。
- 只读对照固定 NSH 的 `crates/nsh-platform-android/java/com/longbridge/nsh/NshView.java`：该类继承 FrameLayout，初始化可聚焦，`FOCUS_BEFORE_DESCENDANTS`；`focusForKeyboard()` 在空焦点路径上可以请求宿主焦点。`Mounter.java` 的 `focusManaged()` 又会拒绝未 shown 的目标。因此 ref 阶段请求标题焦点并不保证最终焦点；旧 TSX 同时在 ref/effect 和列表 ref 回调中过早发焦点请求。
- **已证实的是原焦点 View 消失、最终宿主获得焦点，以及宿主身份。**没有给固定 NSH 或 Android framework 插桩，未证明这次具体由哪个 framework 回退调用或 `focusForKeyboard()` 分支接管，也未证明每次标题请求都恰好被 `isShown()` 门禁丢弃。`hideKeyboardIn()` 只处理 text editor，不能把列表 Box 的交接归因于那条路径。内部交接调用栈仍未定，不据此登记“必须改 NSH”。

### 8.2 先红的行为回归与最小 TSX 修复

新增 [DetailFocus.test.tsx](../../tests/nsh_candidate/DetailFocus.test.tsx)：390/1280 两档、普通列表/全局搜索四例。打开真实详情后，Enter 必须激活返回按钮；下一次 Enter 必须重开来源项；再检查 Escape 关闭与再次 Enter 重开。固定 headless 公开接口没有 focused 节点查询，故这是**键盘激活与往返行为回归，不是原生 focused 节点断言**；实际节点由 Android XML/层级验证。不用源码契约冒充运行时焦点测试。

修复前 `red.log`，四例均在第一次 Enter 后详情仍存在处失败；失败测试先单独提交：

```text
✗ tests/nsh_candidate/DetailFocus.test.tsx › 详情返回按钮键盘激活与来源项恢复 390 列表 (1.1s)
    expected true to be false
    at <anonymous> (tests/nsh_candidate/DetailFocus.test.tsx:19:49)
error 4 tests: 0 passed, 4 failed (4.6s)
```

最小修复只用现有 `onLayout`、ViewRef 与 `setAccessibilityFocus`：EntryDetail 在首次 layout 后向 `detail-back` 发一次焦点/无动画 reveal 请求，不再在标题 ref/effect 中请求。关闭时记住来源 id，由普通/搜索结果行的 layout 通知完成回焦，不再消耗尚未挂载行的 ref；恢复成功后清除待回焦 id。详情一次性标记阻止后续布局变化重复抢焦点。Escape owner 生命周期、导航顺序和主题样式不变；专用 Escape 夹具只同步私有回调名，仍刻意保持详情外焦点。

最终全目录（含既有空搜索、字段错误/撤权、Escape 等回归）：

```text
✓ 78 tests: 78 passed, 0 failed (1m 48s)
```

### 8.3 Android 键盘与 TalkBack 抽查

预审补记：本次把焦点移到返回按钮后，读屏进详情**不再播报“条目详情：标题”，只听到“返回列表”**；这是本次改动的行为变化，列为 K108 未闭环项，不随“最终稳定到返回按钮”算通过。后续用播报或窗格标题补语境，不靠再次挪焦点。TalkBack 回跳**仅手机档抽查，26/52ms 为单次采样**，不代表稳定时延或宽屏读屏结论。宽屏回焦依赖来源行在关闭详情后重新触发 onLayout；不能把同样 id 仍在树中视为已经保证回焦。

最后一轮处理见 §12：标题用同一焦点位置的公开 announce 补报，不再移动焦点；上面的 26/52ms 保留为历史单次样本，**回跳属于需 NSH 插桩的边界项，本分支不再深挖**，没有随标题播报补回而算通过。

`fixed.log` 两档均记录：Tab 到 `summary-row-0` → DPAD_DOWN 到 `summary-row-1` → Enter 打开，focused 为有名称的 `detail-back`；DPAD_RIGHT 到 `detail-lock`，DPAD_LEFT 后 Enter 返回来源行；再 Enter 重开、Escape 关闭，仍返回相同标题的 `summary-row-1`。`fixed-*-{opened,detail-dpad,back-closed,reopened,closed}` 保留截图、树、focused JSON、配置、activity/accessibility/input_method 转储；`detail-gallery.png` 已目视复核，返回/关闭按钮及回焦列表项均可见，只有合成数据。**本场景键盘落点可由 TSX 修复，未改 NSH；未扩称全部键盘验收通过。**

手机另开 TalkBack 抽查。实际 `TYPE_VIEW_ACCESSIBILITY_FOCUSED` 与 TTS fragment 在 `talkback-logcat.txt.gz`，提取到 `talkback-focus-events.json`；采集动作期间不运行 uiautomator，避免 UIAutomation 暂停读屏服务。读屏最后停在“返回列表”；用户 Tab 后停在“锁库”，空闲阶段没有再次返回详情按钮；Escape 后最后停在原 `summary-row-0`。**并非完全无瞬态扰动**：进入时出现“返回列表 → 空名宿主 → 返回列表”（约 26ms），关闭时出现“来源行 → 宿主 → 来源行”（约 52ms）；宿主事件的 `focused=false`，这是 accessibility focus 的短暂同步，不是键盘最终落回宿主。完整零回跳、中文听感与整页读屏未通过本抽查证明，瞬态责任层仍未定，不以最后稳定掩盖中间事件。

为反证这是修复版独有的读屏问题，又临时装回 `5dc71d0` APK，以相同日志设置采集 `baseline-talkback/`：进入详情时 accessibility focus 直接停空名宿主，随后 Tab 到 `global-open`，而非详情返回按钮。最终已重装修复版（`reinstall-fixed.log`）。对照支持最终落点改善，不把它当成瞬态调用链已确认或完全无损证明。

TalkBack 调试日志临时提高 verbosity，原偏好文件逐字节恢复，原服务/触摸探索、IME/子类型/启用列表、字号、夜间模式、尺寸/密度及 non-root adbd 均复核。首轮 baseline 恢复又遇启用 IME 列表即时断言失败；原日志保留，恢复脚本改为先等待读屏绑定再显式恢复 IME，独立复核和修复后两轮恢复均成功，不把首次命令退出码称为通过。

```text
TALKBACK_PREFERENCES=RESTORED (byte comparison)
RESTORE=PASS (1080x2400/420dpi reset; original IME/subtype/list, font/night; TalkBack bound/touch exploration; non-root adbd)
```

### 8.4 聚焦边框是否推动导航内容

按预审备忘另取 `fixed-{phone,wide}-nav-{before,after}`，只改变键盘焦点、不激活导航。“验证”仍未选中；对应 XML、`-nav-geometry.json` 与同绝对坐标裁剪的 `nav-shift-gallery.png` 已核对。**存在轻微位移，不登记无位移通过，也未在本轮改样式：**

| 原生像素 bounds | 聚焦前 | 聚焦后 |
| --- | --- | --- |
| 手机 tab-1 | `[216,2169][432,2321]` | `[214,2169][438,2321]` |
| 手机“验证”文字 | `[292,2262][356,2300]` | `[294,2262][358,2300]` |
| 宽屏 tab-1 | `[18,314][281,386]` | 不变 |
| 宽屏“验证”文字 | `[77,337][123,364]` | `[80,337][126,364]` |

手机文字/图标右移 2px（约 0.76dp），项目宽度也变化；宽屏文字/图标右移 3px，即 2dp，与新增 border 占据布局空间相符。焦点环仍可辨，但“无内容位移”未满足，留待后续单独处理。K108 **DOING**：IME 遮挡复现/分类为下一切片，尚未开始修复；读屏瞬态、导航位移及完整键盘矩阵未闭环。K091/K107 冻结历史、生产 writer、真实库写入、真机/发行包/独立复核门禁不变。

## 9. 手机 IME 遮挡原场景复现与分类（2026-12-07）

证据：`~/k090-logs/k108-ime/`，含驱动、APK、截图/XML、activity/accessibility/input_method/window 转储、logcat、只读源码快照与 SHA256SUMS。先查磁盘约 4.4G；使用原 keex35，1080×2400 / 420dpi、原字号、预装 Gboard，不新建 AVD、装工具链、重建或修改固定 NSH。仅公开合成数据。

### 9.1 原步骤与两包对照

先读 K091 §14 的 `phone-reread-result.png`、`phone-nav-direction-1.png`、focus.jsonl 与 drive.py；沿用解锁、搜索 Login、读取、Shift+Tab 回字段、Ctrl+A/Delete/input text、DPAD_LEFT/RIGHT、Tab 到读取、清空/读回、Tab 到底栏、DPAD_RIGHT。不是只在锁库页点主密码后跳导航；本轮全程没有打开详情。

当前头 628295b APK SHA-256：`11d119615d1c54c86f84768bedceecc41d7e4cd0849f759d0734306585698967`；23939e3 旧候选：`925c755c4267640c30212ff81fb27bf86aeed350377f82e679fdc1f7021a707d`。旧包沿用 K091 实测文件；`git diff 23939e3 3a13dcf -- tests/nsh_candidate` 为空，确认这段历史只有文档变化，不冒充本轮从旧提交重建。标识与源码版本见 versions.json。

**当前头和旧包均复现**，以下为主对照的屏幕物理像素：

| 阶段 | 当前头 focused bounds | 旧包 focused bounds | IME 顶边 / 可见性 |
| --- | --- | --- | --- |
| 字段输入 | `[116,1372][965,1483]` | 相同 | y=1517，字段可见 |
| Tab 到读取 / 清空后读回 | `[81,1511][535,1627]` | 相同 | y=1517，读取主体被盖，仅顶部约 6px 在键盘上方 |
| Tab 到密码导航 | `[0,2169][224,2321]` | `[0,2169][216,2321]` | y=1517，整项被盖 |
| DPAD_RIGHT 到验证 | `[214,2169][438,2321]` | `[216,2169][432,2321]` | y=1517，整项被盖 |

`head/old23939-{field,field-tab-read,reread,nav-tab,nav-dpad}` 的截图与真实 focused 节点配对；不把树中存在或 focused=true 当屏幕可见，也不把新增焦点环的几何差异解释成 IME 修复。

### 9.2 设备状态反证与上次未复现的差异

原驱动只写 `accessibility_enabled=0`，没有清空 enabled_accessibility_services。本轮照做后，两包转储都显示 **TalkBack 实际仍绑定、触摸探索仍启用**，因此主对照不是“无读屏”验收；K091 当时缺少同阶段服务转储，不能倒推其实际绑定状态。

另在两包显式清空服务列表重跑同一字段/硬件输入路径：服务确实未绑定，但字段阶段就没有完整 Gboard，IME source 顶边为 y=2337（底部仅 63px），Tab/DPAD 后也没有遮挡。`mInputShown=true` 在此仍为真，不能仅据它断言完整键盘可见。该组没有保持主对照的初始键盘高度，不能单独证明 TalkBack 是保持 IME 的原因。另存 head-explicit 控制：严格停用服务后点击字段尝试显式打开 Gboard，但截图/window 仍只有底部 63px，未构成“完整 IME 已打开后 Tab”的等初态对照。首次驱动误把 XML bytes 当节点导致异常，原错误和修正后的重试均保留。

上次 §3 的锁库页、严格停用读屏、点击主密码后跳导航，与本次已解锁字段读回路径及实际服务状态都不同；详情绑定在本轮未挂载，不能归因于 Escape 或详情回焦改动。服务是否绑定与键盘展示形态在本轮相关，但哪个 Gboard/Android/读屏调用维持或隐藏 IME 尚未跟踪，不将相关性称根因。

### 9.3 TSX / NSH 边界：未定，未修复

源码依据补充：固定 `Mounter.java::inputFocused` 只在 InputBox 获焦时设置 `this.focused = input`，失焦置空；`keyboard(int screenTop)` 使用 `focused == null ? null : scrollAround(focused)`，没有聚焦输入框就不为新按钮选取 ScrollBox，且仅对该输入框外层 scroll 执行 `setContentPaddingBottom(covered)`。NshView.publishEnvironment 在 `ime != keyboard` 时才调用 mounter.keyboard；不能仅因 TSX 子 Scroll 已缩短，就推定原生 covered 已重算为 0。对应只读快照保存在 `~/k090-logs/k108-ime-tsx/sources/`，没有插桩固定 NSH。

本节的主问题是**软键盘开着，同时用硬件 Tab/DPAD（adb 注入）移动焦点**；它与纯触屏点按钮/拖动的焦点、dismiss 和 keyboardShouldPersistTaps 路由不同。本轮不从硬件 Tab 结果外推纯触屏失败或通过；隐藏键盘后的按钮可见也不是等价修复。

- 固定 NSH 的 AppActivity 创建 NshView，并经 DevActivity.edgeToEdge 设置 decorFitsSystemWindows(false)。NshView 的默认 resize 选择、onApplyWindowInsets/publishEnvironment、onSizeChanged 与 KeyboardAnimation 都已处理；API 35 从 Type.ime 取 bottom 并发 Native.environment，不能称 NSH 完全没有 insets 支持。运行窗口是 AppActivity，转储含 resize/IME source；具体 Java 方法调用没有插桩，源码派发链与运行几何分开陈述。
- 反证“inset 没送到 TSX”：当前头从 IME 顶边 2337 到 1517，滚动内容 native Box 高度从 2174 到 2994，恰增 820px，内部固定内容高度不变；NshView 仍为 1080×2400、Scroll viewport 仍为 1080×1802。与 App 内容层 `paddingBottom: env(keyboard-inset-height)` 消费相符，避让量进了内容而不是缩短 viewport；这是几何证据，不是 Java 调用追踪。
- App 已用 safeArea；底栏只用 safeArea.bottom，未用 IME inset，且处于主 Scroll 外。VaultPanel 的普通字段/读取操作没有显式 reveal；已有 focusDetailControl.reveal 只用于详情往返，本轮没有执行。
- NSH Mounter.inputFocused/revealFocused 记录 InputBox；失焦清空该记录。keyboard(screenTop) 给围绕输入框的 ScrollBox 加底部 padding，ScrollBox.reveal 会扣这段 padding；Tab 到普通按钮走 requestFocusFromTouch / 系统 ScrollView.requestChildFocus，而源码明确后者不按 padding 计算可见区域。与“输入框可见、随后按钮被盖”吻合，但未插桩定位具体滚动调用。

**分类未定**：TSX 底栏布局缺口已定位，但未证明根层 inset/reveal 替代与 NSH 输入框自动 padding、键盘显隐、读屏焦点可无损共存；也没有证据排除 TSX 方案而判“必须改 NSH”。直接隐藏 IME 不是本任务要求的避让修复。本轮只封存证据，不改 UI/NSH、不补伪运行时测试、不登记已修；下一步需要隔离根层避让与原生输入框 padding 的耦合及显隐时序，再决定修复层。

两轮对照结束均恢复原 IME/子类型/启用列表、TalkBack 绑定/触摸探索、字号/夜间模式、尺寸/密度，确认 non-root adbd；当前头 APK 重新装回。K108 **DOING**，完整矩阵、真机、生产 writer、真实库写入、发行包与独立复核门禁不变。

## 10. 详情焦点预审补充（2026-12-07）

DetailFocus 四例重开详情增加标题断言，并固定普通列表查询，确认返回/重开同一“登录 Login”而非仅有详情容器。VaultPanel 在普通/全局换查询、关闭全局上下文及 clearUi（含锁库/撤权）时清空 returnFocus，避免未消费的旧行请求跨上下文遗留；正常关闭详情仍只在匹配来源行 layout 时消费一次。

新增三项 **待回焦清理源码契约回归，不是运行时焦点断言**，检查 UI 查询回调接入与查询/锁库清理；修复前 3 failed，修复后与四例真实键盘重开标题回归一并进入全目录门禁。公开 headless API 无 focused 节点查询，本轮未复现原生快速事件时序中的旧行抢焦点，不以源码守卫冒充该时序已通过。日志在 `~/k090-logs/k108-detail-followup/`。未重建 APK/重做读屏或宽屏 onLayout 抽查；新增清理行为原生未验证。导航透明常态边框为可选项，本轮不做，保留位移记录。§8.3 的标题语境丢失、手机单次瞬态与宽屏依赖均仍未闭环。

## 11. IME 外层 TSX 单轮实验（2026-12-07）

### 11.1 唯一变体与源码契约

从 130f731 同分支开始，磁盘先查约 4.2G；只尝试一个 TSX 变体：把 App 的 `env(keyboard-inset-height)` 从 Scroll 内部内容 View 移到包住主内容和导航的最外层 View。底栏原已在该容器内，无须改导航顺序或隐藏底栏；未修改固定 NSH、IME、工具链或 AVD，仅使用合成数据。

先补 **外层键盘避让源码契约回归，不是运行时可见性断言**：检查外层开标签消费 inset 且整页只消费一次。`red.log` 为 1 failed，移动后 `contract-experiment-green.log` 为 1 passed。它只证明必要配置，不覆盖原生 padding、布局/reveal 时序或 TalkBack。因原生验收未通过，**App 实验与该实验契约均已撤掉，没有提交失败代码或把契约绿当修复通过**；原补丁保留在 `experiment.patch`、`app-experiment.patch`。

证据：`~/k090-logs/k108-ime-tsx/`，含 APK、脚本、只读源码快照、原始错误/续测、截图/XML、focused 节点、activity/window/accessibility/input_method、logcat 与 SHA256SUMS。设置 `CARGO_PROFILE_DEV_DEBUG=0` 后打包；首命令遗漏 ABI，进入默认 ARM 构建后停止，保留日志，随后明确 x86_64。只有一个实验 APK，SHA-256：`447beaff90fe36c51b3092d7a38f1daf1a4d0a1a72ca0784532b7e490df3c697`，debug 密钥签名，不是发行验收。

### 11.2 验收结果：未通过

| 场景 | 实际结果 | 判定 |
| --- | --- | --- |
| 手机，TalkBack 实际绑定，完整 Gboard 顶边 y=1517 | Scroll viewport 从原 1802px 缩到 919px；读取 `[81,691][535,807]`，底栏密码 `[0,1286][224,1438]`、验证 `[214,1286][438,1438]`，Tab/DPAD 后全部在键盘上方 | 读取/底栏露出这一项达到，但不能单项抵扣其余验收 |
| 同一完整 IME / 919px viewport 下回字段 | 字段原本已完整可见 `[116,1013][965,1124]`，聚焦输入后变为 `[116,552][965,663]`，额外上移 461px；字段高度、viewport 与 IME 顶边未变 | 未达到输入框不额外顶起；具体滚动调用未插桩 |
| 追加仅 Shift+Tab 的反证，不输入文字 | IME 从工具条态 y=2337 打开到 y=1517，native InputBox 内部编辑器仍有 `.F......`；此时 XML 无可见 field/聚焦节点，截图显示字段已被缩短 viewport 下缘裁掉，后续 Tab 到读取才露出 | 输入框首次打开与布局后的 reveal 闭环仍失败，不能把树无 focused 当成原生焦点丢失 |
| 手机，明确清空 enabled_accessibility_services 并关总开关 | 转储确实无绑定 TalkBack；字段、读取和导航可达，但 Gboard 全键盘未打开，IME 顶边仅 y=2337 | 已跑真关服务路径，但不算完整软键盘同初态验收通过 |
| 模拟 w1120dp / 240dpi，服务真关 | 仍是双列与同序侧栏，读取和导航 Tab/DPAD 可达；IME 仅底部 48px，不是完整软键盘 | 只作宽屏非完整 IME 回归抽查，不扩称宽屏完整 IME 通过 |
| 收拢完整键盘 | 点 Gboard 收起控件后成为工具条态，IME 顶边 y=2337；底栏从零 inset 冷启动的 y=2169 移到 y=2106，viewport 从 1802 变 1739，仍残留 63px 根层缩量 | 未拿到“收起后无残留空白”的完整闭环，不把工具条态冒充零 inset |

`experiment-gallery.png` 与对应原图已目视核对，均为公开合成数据。首轮 KEYCODE_BACK 后候选不在导树中，该阶段捕获断言失败，不算“键盘正常收起”；后续改从 IME 控件收拢，原错误保留。续测脚本首次模块同名循环导入失败，修正导入后才取得后续记录；仅更改仓库外驱动，没有第二个 TSX 方案。

### 11.3 责任与去向

本轮证明“内容 padding 改根层 padding”能缩短 Scroll、露出按钮/底栏，但**未证明不会重复避让或漏掉重布局后的输入框露出**。尝试反驳额外移位是否仅由键入引起时，仅 Shift+Tab 也记录到输入框仍有原生焦点但不可见，不能将全部问题归结为录入文本长度。

固定源码中，Mounter.keyboard 在输入框周围设置 padding 并 post revealFocused；NshView 先在 `ime != keyboard` 分支调用它，再发布环境。子 Scroll 因 TSX inset 重布局不等于再次经过该分支，不能假设 covered 必然重算为 0。源码路径、实际 viewport 缩短和输入框异常相符，但本轮没有跟踪每次函数调用/原生 padding 数值，**“旧 padding 未及时重算或 reveal 早于子布局”仍是候选机制，不冒充已证实根因**。

按单轮实验失败的边界，撤掉实验并转独立 **K109 TODO：需 NSH 的 IME 避让复核/修复**，不改本地固定 NSH。这个去向不等于已经排除所有其他 TSX 方案；应由原生层跟踪输入框、普通按钮、子 Scroll 重布局、padding 和 reveal 的顺序，再验证完整 IME 下的真开/真关读屏、手机/宽屏与收起恢复。纯触屏点击表单另验，本轮硬件 Tab/DPAD 结果不外推。

### 11.4 保留的小修与恢复

翻页/列表同词重搜共用 `page()`，全局同词重搜/分页共用 `searchGlobal()`；两处新增清空 returnFocus，不等查询文字变化才丢弃旧来源行。两项 **同词重搜清理待回焦源码契约回归，不是运行时焦点断言** 修复前均失败；与既有详情重开、搜索空值/错误、锁库撤权一起进入最终目录门禁。只保留这项独立小修，未用源码契约宣称原生快速事件竞争已复现/修复。

最终装回实验前设备 APK（628295b 阶段，SHA-256 `11d119615d1c54c86f84768bedceecc41d7e4cd0849f759d0734306585698967`）；130f731 及本轮回焦清理没有另行重建到恢复包，不混称最新版 APK。恢复原 IME/子类型/启用列表、TalkBack 服务绑定/触摸探索、字号/夜间模式、手机尺寸/密度与 non-root adbd；原始恢复输出保存。固定 CLI 和两个缓存软链接均保留，结束约 4.0G。K108 **DOING**，K109 **TODO**；详情读屏标题语境、单次瞬态、导航位移、完整矩阵和既有生产门禁仍未闭环。

## 12. 最后一轮导航与标题小修（2026-12-07）

证据：`~/k090-logs/k108-final/`。先查磁盘 3.9G；只重建一次 x86_64 APK（`CARGO_PROFILE_DEV_DEBUG=0`），本轮所有原生采样均使用它，包含 130f731、86289b4 的 returnFocus 清理。APK SHA-256：`4d474ae4455132c0f10dab9f0c6ce4217dfacb60dad3c24d35f063557e137a8e`。不改固定 NSH，不再做 IME 实验。

### 12.1 导航边框占位

先新增 `导航占位边框源码契约回归_不是运行时位移断言`，修复前过滤运行结果：

```text
error 1 test: 0 passed, 1 failed (2.0s)
```

红测单独提交。App.tsx 导航项常态增加 `borderWidth: 2`、`borderColor: "transparent"`，与既有 buttonFocus 相同宽度，聚焦只换色；导航顺序不变。**这是源码契约回归，不是运行时位移断言**，运行时另由同 APK 截图/XML 对比。

手机与 w1120dp 均以 Tab 到未选中的“验证”，DPAD 再到“证件”，不激活导航。`{phone,wide}-nav-geometry.json` 保存项目、图标、文字全部 bounds，聚焦前后一致；`nav-stable-gallery.png` 使用相同绝对坐标裁剪，已目视复核，内容未移动、焦点环可辨且未裁切。本轮只用原暗色设置，未重跑亮色矩阵；颜色/token 沿用 §7 既有验证。

| bounds（原生像素） | 聚焦前 | 聚焦后 |
| --- | --- | --- |
| 手机 tab-1 | `[216,2169][432,2321]` | 不变 |
| 手机“验证” | `[292,2262][356,2300]` | 不变 |
| 宽屏 tab-1 | `[18,314][281,386]` | 不变 |
| 宽屏“验证” | `[80,337][126,364]` | 不变 |

### 12.2 标题播报单轮抽查

只读确认固定 NSH `docs/dev/elements.md:154` 公开 `announce(message)`。在 EntryDetail 首次 layout 的既有 `props.focusBack(back)` 同一处调用 announce，内容为“条目详情：”加当前标题；没有另移焦点、延时或改 NSH。

手机只开一轮 TalkBack，提高日志级别采集，动作期间不导 uiautomator 树。截图 `tb-opened.png` 的返回按钮焦点与标题均可见。完整标题对应独立 utterance，成功完成在用户下一次 Tab 之前（暂停 8 秒）：

```text
06:45:09.352 Speaking fragment text="返回列表", utteranceId=talkback_5
06:45:09.361 Speaking fragment text="返回列表. Button", utteranceId=talkback_6
06:45:09.394 Speaking fragment text="条目详情：Passkey 旧字段名", utteranceId=talkback_7
06:45:14.763 Received callback for "talkback_7", returned true
06:45:14.764 Speaking fragment text="返回列表. Button", utteranceId=talkback_8
06:45:17.623 I K108_DETAIL: user-next
```

全文有成功完成回调，未被用户下一站打断，按此保留 announce。**顺序并非只有一次“返回→标题”：标题后仍有重复“返回列表”**；不隐去重复焦点语音，不把局部标题补回算成整体读屏无扰动、中文人工听感或宽屏读屏验收。原始日志、`speech-order.txt`、`title-result.json` 保留顺序依据；§8.3 的 26/52ms 仍只是旧手机单次采样，**需 NSH 插桩的边界项，本轮不再深挖**。

### 12.3 详情往返与回焦清理补验

列表/全局搜索 × 手机/w1120dp 均检查：Tab 找到来源行，Enter 开详情，Tab 到锁库、DPAD_LEFT 回返回按钮，Enter 返回同一来源 id，Enter 重开后 Escape 再返回。`detail-roundtrip-gallery.png` 与对应原图已目视复核。宽屏仍依赖来源行关闭详情后重新 onLayout，没有新增更强生命周期保证。

对 130f731/86289b4 的普通操作补验如下；手机先关详情再改查询等操作，宽屏还覆盖详情仍打开时操作左侧。**这些是有等待的原生状态采样，不是 close/query 同帧快速竞争或无中间瞬态的证明。**

| 场景 | 手机实际最终焦点 | 宽屏实际最终焦点 |
| --- | --- | --- |
| 换普通查询并搜索 | search-submit；随后 Escape 不抢行 | 空名全屏宿主；详情已关，无旧行焦点 |
| 普通同词重搜 | search-submit；随后 Escape 不抢行 | 空名宿主；随后 Escape 仍为宿主 |
| 下一页 / 上一页 | next-page / previous-page | 下一页回宿主；上一页为 previous-page |
| 详情锁库 / 重解锁 | 宿主 / unlock，新行没有抢焦点 | 宿主 / unlock，新行没有抢焦点 |
| 全局换查询并搜索 | global-submit | global-submit |
| 全局同词重搜 | global-submit | global-query，不是 submit 或旧行 |
| 全局详情锁库，再 Escape | global-query，再回 global-open | global-query，再回 global-open |

**清理补验只能算部分通过**：采样未见旧来源行抢焦，但宽屏普通查询、同词重搜、翻页后未保持命名发起控件，而是回空名宿主；全局同词重搜回查询框。`continuation.log` 保留要求 search-submit 却得到 android:id/content 的原始断言失败，`wide-boundaries.json` 保留后续偏离，不将放宽为“无旧行焦点”的观察伪装成原断言转绿。本轮不再改 UI、不重建；未对基线复测这些新观察，是否既存及 TSX/NSH 责任均未定。K108 仍 DOING。

首段驱动误引用不存在的额外 `sample-revoked` 探针而中断，`native.log` 原错误保留；该额外探针不属于本轮验收，删除后分段补完解锁/全局/宽屏观察。仓库外 `native-final.py` 是修正版，首段运行时仍加载旧版本，故 traceback 行文本与修正版可能不一致。`native.log`、`continuation.log`、`wide-completion.log` 共同描述分段过程，不称单条连续流程全通过。图库最初用维护 Python 3.12 缺 PIL，确认系统 Python 已有 PIL 后改用系统解释器生成，未安装依赖。

### 12.4 门禁与最终恢复

```text
✓ 84 tests: 84 passed, 0 failed (1m 53s)
```

最终 check.py、index 与差异检查输出保存在证据目录。TalkBack 偏好逐字节恢复；最终保留本轮 APK，设备安装包哈希与 §12 开头一致，adbd 为 uid=2000(shell)。恢复原 IME/子类型/启用列表、读屏服务绑定/触摸探索、字号/夜间模式和手机尺寸/密度，最后两次核对均为：

```text
RESTORE=PASS (1080x2400/420dpi reset; original IME/subtype/list, font/night; TalkBack bound/touch exploration; non-root adbd)
```

截图、XML、focused JSON、原生层级/转储、日志、脚本与 APK 均纳入 SHA256SUMS 并校验。仅合成数据；固定 NSH、CLI、两个既有缓存软链接、K091/K107 冻结历史与生产门禁不变。保留 K108 DOING、K109 TODO；完成本轮后停手，不追加焦点/IME 方案。

## 13. main 整合与跨平台开放项归口

本地整合基于含 PR #18（K107）、#20（Apple 测试修正）的 main。仅重放 b2499c1 后的 K091/K108 链，没有重放已合入的 #18 提交；保留 main 的 Apple 证据、测试修正与 K107 结论，历史采样及门禁数字仍指各自当时版本。本轮只改测试与交接文档，不改 TSX 产品逻辑、固定 NSH 或重建 APK。

### iOS 键盘开放项

归口 [K091 Apple §10](K091_APPLE.md#10-2026-12-07-ios-剩余-4-条失败排查与测试侧修正) 两项，K108 未关闭：

1. iOS 模拟器的硬件 Tab 被写进 UITextField/搜索框，驱动注入后查询值出现 `登录 Login\t\t\t`；headless iOS 平台未写入文字。真机/iPad 硬件键盘未验，驱动注入与真实按键事件是否等价未定，不据此确认 NSH 缺陷。
2. 点按全局搜索结果后直接 Escape，#20 当时 native iOS 模拟器能退出详情、headless 无响应，因此临时用返回按钮退出详情。K108 现已用 `keymap.bind("escape", ..., { when: "always" })` 消除详情内焦点前提；`GlobalSearch.test.tsx` 的「全局搜索回车提交、点按结果与 Escape 返回」改回点按后直接 Escape，新增详情已关闭断言，保留搜索仍在、查询不变及第二次 Escape 才关搜索的断言。**未在 iOS 运行**；本机 headless 结果不能抵扣 iOS/真机/iPad 复测，历史差异不因代码存在就算跨平台闭环。

### 交接时不可丢失的原生待办

- 历史 26/52ms 为手机单次 accessibility focus 宿主回跳，独立登记 [K110 TODO：需 NSH 插桩的读屏焦点瞬态](../TASKS.md#需-nsh-插桩的读屏焦点瞬态)。需跟踪实际焦点/事件/TTS 顺序、补重复采样及宽屏，不以最终稳定或标题播完算无扰动，不随 K108 关闭而丢失；本轮未深挖，固定 NSH 不改。
- 宽屏详情开着时换查询、同词重搜、翻页，§12 记录最终焦点回空名宿主。**接手先在 628295b 包上复测是否既有行为**，再与当前版本相同步骤、布局、配置对照；审查猜测为左列重建卸载触发按钮，未验证，不写成根因或已证实回归。本轮未安装旧包或新增原生实测，保留原失败和责任未定。

### 2026-12-13：PR #21 合入后的宽屏基线复测

上段保留整合时的待办；本次已完成该对照，**定性为 628295b 已有行为，不是其后 returnFocus 清理或 main 整合新引入**，未修复，K108 仍 DOING。仅记录普通列表的键盘焦点，不扩称全局搜索、TalkBack 或完整矩阵验收。

- 基线直接复用 `~/k090-logs/k108-detail-focus/apk/keex 合成实验.apk`，原 628295b 修复阶段的留存包；SHA-256 `11d119615d1c54c86f84768bedceecc41d7e4cd0849f759d0734306585698967`，与原 SHA256SUMS 一致，未重建基线。
- 当前包从含 #21 的 `origin/main = 9f149d93780bb1ff01e48538d773140a19b63378` 构建，固定 NSH `2f51d8611677c8a6bbad937b39756e8d0cc45350`，`CARGO_PROFILE_DEV_DEBUG=0`；APK SHA-256 `b45935df6d1cc8336ed2f924f4339dcf1b56b9cbb3c3ee8be177fefa274948ad`。未改 TSX 或固定 NSH。
- 同一 keex35，1680×2560/240dpi（w1120dp），原暗色/字号，明确清空读屏服务并核对 TalkBack 无绑定；Tab 定位、Enter 激活。两包均解锁基础库，先开首条详情，再在左列输入 `Login` 后提交；重开结果详情后不改查询再次提交；清空查询并重新打开首条详情后按下一页。每次操作前详情均存在、发起按钮确实聚焦，操作后均关闭详情、回宿主，再 Escape 仍在宿主。基础库初始首项标题在两包不同，均按 `summary-row-0` 进入；Login 筛选后的标题同为「登录 Login」，不把初始行顺序视为相同或对排序差异归因。

| 操作前详情打开 | 628295b | 当前 main |
| --- | --- | --- |
| 换查询后提交 | search-submit → NshView | search-submit → NshView |
| 同词重搜 | search-submit → NshView | search-submit → NshView |
| 下一页 | next-page → NshView | next-page → NshView |

uiautomator 只能看到相同 testID 重现；另存 `dumpsys activity top` 的原生实例 hash，确认不是把新旧同名控件误作同一实例。以换查询为例：基线左列 `f6a03e9 → 5a64450`，原聚焦搜索按钮 `efbdcb8` 从活动层级消失，最终 `.F......` 在原 `NshView{709c41a}`；main 左列 `4431470 → 5960a13`，原按钮 `a6aa31b` 消失，焦点到 `NshView{f322361}`。同词重搜、下一页也均是原左列/按钮移出层级、替换实例后落宿主，详见 `analysis.json` 六组 hash。

**审查猜测的节点级部分已验证**：两包单纯开详情时原来源行及左列实例就消失，左列虽然仍可见但已是新实例；从搜索按钮按 Escape 关闭详情，原搜索按钮也消失，显式关闭路径最终恢复到新实例的同名来源行。反证对照为两包各做「详情本来已关闭」的同词重搜和下一页：四组均保留原左列/按钮实例，焦点仍为 search-submit/next-page。故本轮现象不能简单归因于查询结果更新或翻页本身必然清焦点。

源码可达链与观察一致：`VaultPanel.tsx` 的搜索/翻页按钮调用 `page()`，其中 `clearDetail()` 将 `detail` 清空；左列 JSX 条件读取 `(!detail() || props.columns)`，宽屏虽保持可见仍依赖 detail。固定 NSH `crates/nsh-js/src/dom.rs` 的 `insert_run` 调动态表达式、`show/reconcile` 替换返回的节点。本轮未记录 JS 动态表达式逐次调用、mount 事件或 Android framework 焦点回退调用栈，因此只确认节点替换及落点，不把完整内部时序、为何选中宿主或 TSX/NSH 修复责任宣称为已插桩确认，也不试修。

证据 `~/k090-logs/k108-wide-focus/`：`probe.py`、`negative.py` 为两包相同驱动，`baseline*.log`/`main*.log`、逐站 PNG/XML/focus JSON/原生层级、APK、构建日志、原配置和恢复记录、`analysis.json` 均保留并纳入 SHA256SUMS。目视核对两包 `*-opened.png` 与 `*-query-after.png` 的双列详情开/关状态，焦点身份以 XML/原生层级为准。测后恢复原安装 APK（SHA-256 与测试前一致），IME/子类型/启用列表、TalkBack 绑定与触摸探索、字号、1080×2400/420dpi、夜间模式及 non-root adbd 复核通过。

### 2026-12-13：columns 优先短路单轮实验，因关闭回焦回归撤回

仅尝试一个变体：普通列表及全局搜索左列的 `(!detail() || props.columns)` 改为 `(props.columns || !detail())`，宽屏先判断 columns，不读取 detail；其余 TSX 与固定 NSH 不改。只构建一个实验 APK，SHA-256 `6ac12d4c0e5fe8d55a722e89bd60d1aa29386361eee4497af47b768b1cd8142e`。**保住按钮的局部目标达成，但宽屏关闭详情回焦回归，不满足无回归要求，已撤掉两处代码及实验专用测试；最终候选目录与 1b43985 一致，仅提交证据，不追加第二轮修法。** K108 仍 DOING，后续留给 NSH 插桩/布局回调时序复核，不据此声称所有 TSX 方案均不可行。

先补两项 headless 键盘行为回归，断言提交后 Tab 仍进结果、翻页后 Enter 可继续激活下一页，不冒充原生实例 hash 查询。修复前 `red.log`：

```text
✗ tests/nsh_candidate/WideFocus.test.tsx › 宽屏详情换查询后 Tab 仍从搜索按钮进入结果 (1.4s)
    expected false to be true
✗ tests/nsh_candidate/WideFocus.test.tsx › 宽屏详情翻页后 Enter 仍激活原下一页按钮 (6.5s)
    the condition never held in 5000 ms
error 2 tests: 0 passed, 2 failed (8.3s)
```

调整后两项均通过，但完整实验目录门禁 `89 tests: 88 passed, 1 failed`；既有 `DetailFocus.test.tsx:27` 的「详情返回按钮键盘激活与来源项恢复 1280 列表」在 Escape 关闭后再次 Enter 无法重开详情，报 `expected false to be true`。未改既有测试来迁就实验；恢复源码后重跑目录为 **87 passed, 0 failed**。首次把多个测试路径传给 CLI 被拒绝（仅接受一个 PATH），改跑目录，原 CLI 报错保留。

原生对照沿用上一轮驱动，新跑留存 main 对照包（三项）及唯一实验包（三项），不是拿历史观察替代本轮六组；另跑两包各两项「详情原本已关闭」反证，共四组。keex35 同为 w1120dp、暗色/原字号、明确停用 TalkBack；同样按 Tab/Enter 换查询 `Login`、同词重搜、下一页，逐站记录 XML、原生实例 hash、焦点和 Escape 后落点。

| 详情打开时操作 | main 对照包 | 唯一实验包 |
| --- | --- | --- |
| 换查询提交 / 同词重搜 | 原按钮与左列移出层级，焦点 NshView | 左列 `1d96956`、搜索按钮 `ca65c42` 保留，焦点 search-submit |
| 下一页 | 原按钮与左列移出层级，焦点 NshView | 同一左列、下一页按钮 `87ca28d` 保留，焦点 next-page |
| 详情原本关闭的重搜/翻页反证 | 两组保留按钮/左列实例及命名焦点 | 两组保留按钮/左列实例及命名焦点 |

**原生也出现关闭回焦回归**：实验包宽屏从 detail-back 用 Enter 或 Escape 关闭，均落 NshView，再 Enter 仍未重开详情；从 search-submit 按 Escape 则留在搜索按钮，不再回来源行。源码仍通过来源行 `onLayout` 消费 returnFocus，现象与不再重建左列后的回调依赖一致，但本轮未插桩证明每个 layout/焦点调用的具体顺序，不将该解释写成已确认内部根因。

同一个实验 APK 手机档抽查通过：普通列表及全局搜索 Enter 返回、重开、Escape 返回同名来源项，连续两次 Escape 先关详情保留搜索、再关搜索回 global-open。仅作本轮抽查，不抵扣宽屏失败或完整键盘/读屏验收。目视核对 `experiment-query-after.png` 的搜索焦点环、`wide-return-escape-closed.png` 的关闭状态；焦点身份与实例保留以树/层级为准。

证据 `~/k090-logs/k108-wide-tsx/` 保留实验 patch、已撤专用测试副本、红测/实验失败/最终目录门禁、六组及四组反证原始采样、手机往返、APK、原配置、恢复与 SHA256SUMS。因空间仅清理两份旧的可重建测试宿主缓存（`target/debug/build/nsh-app-keex-nsh-slice-test/{d243c08cbb609c32,dbc56f0c1cd04028}`），未删固定 CLI 或两个软链接。测后恢复测试前原 APK 并比对 SHA-256，IME/子类型/启用列表、TalkBack 绑定/触摸探索、字号、手机尺寸/密度与夜间模式均复核通过；未留下实验包。

## 14. iOS/macOS 补测归档（main 9f149d9）

本节完整读取并归档 macOS 子会话报告 `~/k090-logs/k108-ios-escape/macos-session-report.md` 及精确计数补充 `~/k090-logs/k108-ios-escape/macos-skip-counts.md` 的结论，不是在本 Linux 会话重跑 Apple 测试。原报告附 headless.log、ios-full.log、ios-full2.log、macos-full.log、main-tab.log 五份完整日志的附件地址，计数补充另附 main/base GlobalSearch 日志地址；本节依据两份报告，未独立下载核对附件。**全部为 iOS 模拟器或 macOS 本机虚拟机结果，不代表真机或 iPad 验收。** K108 仍 DOING。

### 环境与命令

源码 main `9f149d9`；iPhone 17 模拟器、iOS 26.5，UDID `EDD9B083-63F1-44E6-9A7B-0A6964CC2561`；Xcode 26.6（17F113）；NSH 0.6.1（固定 `2f51d86`）、rustc 1.100.0；宿主为 macOS 虚拟机。报告记录磁盘曾两次报 `No space left on device`，清理 NSH target 内可重建旧缓存并清空一台闲置模拟器数据后重跑；不据此推定偶发测试失败的原因。

在 `~/repos/xeek` 运行，先设：

```sh
export RUSTUP_TOOLCHAIN=stable-aarch64-apple-darwin
export CARGO_TARGET_DIR=$HOME/nsh-k090/target
export CARGO_INCREMENTAL=0
~/nsh-k090/target/debug/nsh test "$PWD/tests/nsh_candidate" --target ios --device EDD9B083-63F1-44E6-9A7B-0A6964CC2561
~/nsh-k090/target/debug/nsh test "$PWD/tests/nsh_candidate/GlobalSearch.test.tsx" --target ios --device EDD9B083-63F1-44E6-9A7B-0A6964CC2561
~/nsh-k090/target/debug/nsh test "$PWD/tests/nsh_candidate/Detail.test.tsx" --target ios --device EDD9B083-63F1-44E6-9A7B-0A6964CC2561
~/nsh-k090/target/debug/nsh test "$PWD/tests/nsh_candidate"
~/nsh-k090/target/debug/nsh test "$PWD/tests/nsh_candidate" --target macos --foreground
```

### 通过数与目标用例收口

| 运行 | 运行器通过数 / 总数 | NSH_SKIP 次数 | NSH_FALLBACK 次数（涉及用例数） | 扣除跳过后实跑通过 | 点按结果与 Escape 返回 |
| --- | --- | --- | --- | --- | --- |
| headless 全目录 | 87/87 | 0 | 0（0 项） | 87（TSX 58） | 通过，7.3s |
| iOS 全目录第 1 次 | 40/58，18 失败 | 15 | 16（12 项） | 25 | 通过，11.1s |
| iOS 全目录第 2 次 | 49/58，9 失败 | 15 | 16（12 项） | 34 | 通过，9.2s |
| iOS 单跑 GlobalSearch.test.tsx | 7/7 | 1 | 0（0 项） | 6 | 通过 |
| macOS 全目录 | 57/58，1 失败 | 1（Lifecycle inactive） | 0（0 项） | 56 | 通过，4.3s |

沿用 [K091 Apple §10](K091_APPLE.md#10-2026-12-07-ios-剩余-4-条失败排查与测试侧修正) 的折算口径：跳过均被运行器计入通过，实跑通过数为 passed 减 NSH_SKIP；headless 无任何标记。87 与 58 相差的 29 项是仅 headless 执行的 Rust 测试，其余 58 项是 TSX。计数补充按标记后紧接的用例结果归属，NSH_FALLBACK 是事件次数，不是额外跳过数。

两轮 iOS 全目录各跳过同样 15 项：App 断点 4、GlobalSearch 宽屏键盘 1、Lifecycle inactive 1、ReminderPreview 4、TemplateForm 4、UnlockState 宽屏 1。各有 16 次回退，涉及 12 项且均通过（App 1、Lifecycle 7、ReminderPreview 1、Scale 1、UnlockState 1、Vault 1；Lifecycle 的确定性屏障用例回退 5 次）。**这 12 项改用设备全屏尺寸执行，不是测试要求的尺寸，不能算要求尺寸下的布局覆盖。** DetailEscape/DetailFocus 共 7 项 open 失败计入失败数，没有跳过标记，不算在 15 项跳过里。

GlobalSearch 宽屏用例「全局搜索回车提交与键盘打开、Escape 返回」**仅在 iOS 跳过，三轮 iOS（两次全目录、一次单文件）均跳过**，0ms 并计入通过；它在 headless 实跑通过（6.3s），在 macOS 也实跑通过（4.3s）。macOS 唯一跳过的是 Lifecycle「非活动后台唤醒均撤销 Rust 权限且恢复不复活」，不是 GlobalSearch。该 Lifecycle 用例虽在 iOS/macOS 耗时约 7s/2.6s，但仅执行解锁和读取，在第一个 inactive 事件即返回，inactive/background/wake 三个事件断言均未执行，故按整项跳过计。

目标用例验证：点按搜索结果后直接按第一次 Escape 仅关详情，搜索框保留且查询仍是“登录 Login”；第二次 Escape 关闭搜索。#21 恢复直接 Escape 后留下的 iOS 未验项据此按**模拟器已验**收口，macOS 本机虚拟机也通过；不据此称 iOS/macOS 全目录通过，不把跳过或全屏回退当作原要求覆盖。

### 失败分类与仍开放项

后续测试侧修正 `7410746`：DetailEscape 3 项及 DetailFocus 4 项统一使用现有 `openSized`（同时覆盖 width/platform 的不支持错误）；不接受参数时每项一次 `NSH_SKIP` 后返回，不作全屏回退、不改断言。macOS 子会话 `0b4fc66b` 已在该提交补测：固定 NSH `2f51d86`，iPhone 17 模拟器 `E0224A22-F874-4B8C-83FB-EB084492C493` 上两轮 iOS 全目录；macOS 用 `--target macos --foreground` 跑一轮全目录。仍仅模拟器/macOS 本机虚拟机结果，不代表真机。

| 7410746 运行 | 运行器通过数 / 总数 | NSH_SKIP | NSH_FALLBACK（涉及用例数） | 扣除跳过后实跑通过 |
| --- | --- | --- | --- | --- |
| iOS 第 1 轮 | 48/58，10 失败（13m 6s） | 22 | 16 次（12 项） | 26 |
| iOS 第 2 轮 | 56/58，2 失败（10m 22s） | 22 | 16 次（12 项） | 34 |
| macOS --foreground | 58/58，0 失败（6m 23s） | 1（Lifecycle inactive） | 0（0 项） | 57 |

以上由本地复制的 `~/k090-logs/k108-ios-open-params/{ios-full.log,ios-full-2.log,macos-full.log}` 核对：与子会话提供表格无计数差异；回退按标记后紧接的用例归属，设备全屏回退不算指定尺寸覆盖。子会话另称跑过 Detail.test.tsx 单文件，但本次未提供该单跑日志，未独立核对其结果。

iOS 两轮跳过均为原 15 + DetailEscape 3 + DetailFocus 4 = 22；这 7 项各为 NSH_SKIP 后 0ms“通过”，原 open 失败不再出现，**行为覆盖仍缺**。与上表 main 历史第 2 轮相比，运行器通过从 49 增至 56、稳定失败从 9 降至 2，但扣除跳过后的实跑通过仍是 34，不是覆盖增加。剩余两项为 Detail「空标题详情使用无标题与无字头像」第 2 轮 `the test did not end in 30 s`（30.4s），及「宽屏切换条目保持列表，详情不保留已读状态」报 `a simulator's screen keeps its device's size`。第 1 轮另 8 项偶发失败（Detail 5、EditorTarget 1、GlobalSearch 2），第 2 轮通过，原因未查清，不改写前述 main 轮次的 9 项偶发历史。

macOS 的 7 项详情测试均有非零耗时、无跳过标记，实际执行通过；此前 DetailEscape「详情 Escape 在焦点位于详情外时仍关闭详情」本轮也通过（916ms），但仅一轮，不能宣称旧问题已修复，重复稳定性仍开放。macOS 唯一跳过仍为 Lifecycle inactive。上方 main 历史计数及下方历史失败记录保留，不用本轮结果覆盖旧记录。

- **iOS 两轮稳定失败 9 项，其中 K108 新增的 7 项实际未执行，登记为 K108 Apple 目标测试不可移植开放项**：DetailEscape 3 项、DetailFocus 4 项均在 open 阶段（0ms）失败，报 `open("./App.tsx"): \`width\` is unsupported on --target ios` 或 `open("./DetailEscapeApp.tsx"): \`platform\` is unsupported on --target ios`。不能写成 Escape/回焦行为已在 iOS 测过或已失败；后续按上述 openSized 修正处理，iOS 行为覆盖仍未补。
- 另 2 项 Detail 稳定失败：宽屏切换条目报 `a simulator's screen keeps its device's size`；空标题详情报 `the test did not end in 30 s`，30 秒内只翻到第 24 条。该文件在 main 与 `83ff468` 上单跑均为同样两项失败（5/7），原报告据此判定不是 #21 引入；不归作 K108 新增的上述 7 项。
- **第 1 轮额外偶发失败 9 项，原因未定**：Detail 5、EditorTarget 1、GlobalSearch 3，第 2 轮及单跑通过。原报告摘录为 `GlobalSearch.test.tsx:38:45 expected false to be true`、`no pressable view matches \`id:detail-read-UserName\``、`\`text:审计 详情屏障已到达\` showing never happened in 5000 ms`。未稳定复现，不推定为本次代码或磁盘问题。
- **macOS DetailEscape 首项仍开放**：「详情 Escape 在焦点位于详情外时仍关闭详情」在 `DetailEscape.test.tsx:25:23` 失败，初态应为“焦点：详情外”，实际为“焦点：其他”。第一次按 Escape 前测试就停止，Escape 行为没有被测到；不能归类为 Escape 路由失败或通过。
- **硬件 Tab 写入搜索框仍开放**：当前 main 的 iOS 模拟器仍可复现。临时测试（跑后已删）解锁、全局搜索“登录 Login”并回车，结果出现后按三次 Tab，查询变为 `"登录 Login\t\t\t"`；`83ff468` 结果相同。仅模拟器驱动注入路径有证据，真机及 iPad 硬件键盘未验，不因目标 Escape 用例收口而关闭该项。

以上补测不抵扣 Android 宽屏实验撤回、IME K109、读屏瞬态 K110 或完整跨平台键盘矩阵的未闭环项。本次归档不改代码、不改固定 NSH、不在本机执行 Apple 测试。
