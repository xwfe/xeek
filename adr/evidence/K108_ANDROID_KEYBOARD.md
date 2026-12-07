# K108 Android 键盘责任层隔离

日期：2026-12-07。任务状态见 [TASKS](../TASKS.md)；背景为 [K091 §14](K091_ANDROID.md#14-android-键盘导航切片2026-12-07)。本轮只修候选实验页 Escape，不改固定 NSH，不重写 K091 已冻结的证据和历史结论。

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
