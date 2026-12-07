# K091：Android 模拟器平台切片

日期：2026-11-22；2026-12-01 补充输入法、大字体和 TalkBack 实测；2026-12-07 补充 1.3/2.0 字体与 TalkBack 联合切片、模拟宽屏与分屏切片。**K091 仍为 DOING。本文件只记录 Android 模拟器（x86_64，API 35）上的实际运行结果；不代表 Android 真机、ARM 设备、其他系统版本或其他平台通过，不是发布包、独立安全复核或性能门槛结论。** 只使用仓库内公开合成样本。

基线：macOS / iOS 切片分支 `devin/1795311320-k091-apple-slice`（`f5ac7a6`），其上叠加本切片。

## 1. 环境

| 项 | 实际值 |
| --- | --- |
| 主机 | Ubuntu 22.04.5，Intel Xeon 8 vCPU（云端虚拟机），31 GiB，`/dev/kvm` 可用 |
| Rust | rustc / cargo 1.100.0，target `x86_64-linux-android`（另两个 ABI 也已装） |
| NSH | 固定提交 `2f51d8611677c8a6bbad937b39756e8d0cc45350` 构建的 `nsh 0.6.1` |
| Android SDK | 用户目录 `~/Android/Sdk`；cmdline-tools 19.0、platform-tools 37.0.3、build-tools 35.0.1、platforms android-35、NDK 27.2.12479018、emulator 37.3.10 |
| 系统镜像 | `system-images;android-35;google_apis;x86_64` r9，Android 15，`userdebug` |
| AVD | `keex35`，Pixel 6 配置，1080×2400 / 420 dpi，RAM 4 GiB，数据分区 12 GiB，`-no-window -gpu swiftshader_indirect` |
| JDK | OpenJDK 17（17.0.20 系列，主机已有） |
| libclang | 用户目录解包的 LLVM 14（K090 已有），经 `LIBCLANG_PATH` 提供给 bindgen；NDK r27 不再自带 libclang |

SDK 由用户授权安装，并经授权接受 Google SDK 许可（`sdkmanager --licenses`）。没有 sudo，没有改全局环境。

磁盘：`nsh test --target android` 的开发宿主会为三个 ABI 各构建一份 debug 运行时，三个 target 目录合计约 46 GiB，开发宿主 APK 3.4 GiB。第一次打包发布运行时时磁盘写满并失败，删掉另外两个 ABI 的构建目录后重跑成功。AVD 默认 6 GiB 数据分区装不下开发宿主 APK（`INSTALL_FAILED_INSUFFICIENT_STORAGE`），改为 12 GiB。

## 2. 代码改动（仅 `tests/nsh_candidate/`）

- `rust/src/lib.rs`：`output_dir()` 在 Android 上改用 NSH 的 `data_dir()`（应用私有数据目录）下的 `outputs`，其他平台仍写 `rust/target/outputs`。原来的路径是编译机上的 `CARGO_MANIFEST_DIR`，设备上不存在。目录在 `save_copy` 取走会话之前获取，失败不会丢会话。iOS 模拟器与 Mac 共用文件系统，原路径可写，已由 macOS / iOS 切片验证；iOS 真机会遇到同样的问题，等有真机时在那边改并验证，这里不动。
- `oracle_check.py`：可用环境变量 `KEEX_NSH_OUTPUTS` 指向从设备拉回的输出目录；默认行为不变。

两个测试在手机目标上退回设备屏幕尺寸的改动来自 macOS / iOS 切片，本切片直接复用。

## 3. `nsh test --target android`（开发宿主，真实触摸与按键事件）

```sh
. ~/android-env.sh   # ANDROID_HOME、PATH、CARGO_TARGET_DIR、LIBCLANG_PATH、LD_LIBRARY_PATH
"$HOME/nsh-k090/target/debug/nsh" test "$PWD/tests/nsh_candidate" --target android
```

```text
✓ tests/nsh_candidate/App.test.tsx › 五导航和合成空态 (3.3s)
✓ tests/nsh_candidate/Denied.test.tsx › 无 network/openUrl 授权必须拒绝而非网络故障 (2.4s)
K091 entries=1000 render_visible_ms=470 计时 scale-1000 offset=50 core_ms=0.496 bridge_ms=4
K091 entries=10000 render_visible_ms=373 计时 scale-10000 offset=50 core_ms=0.331 bridge_ms=3
✓ tests/nsh_candidate/Scale.test.tsx › 规模样本经 TSX Rust 桥分页搜索编辑并拒绝切库旧票据 (35.2s)
✓ tests/nsh_candidate/Vault.test.tsx › 合成 Rust 核心纵向流程 (11.6s)
✓ tests/nsh_candidate/Vault.test.tsx › 错误密码不产生会话 (4.2s)
✓ tests/nsh_candidate/Vault.test.tsx › 尚未调度的解锁也必须能取消 (3.8s)
✓ 6 tests: 6 passed, 0 failed (1m 3s)
```

改动前同一命令是 4 通过、2 失败：两个测试指定了窗口尺寸，手机目标拒绝（`width is unsupported on --target android`）。

三份另存副本从开发宿主的私有目录拉回后交给 oracle：

```sh
KEEX_NSH_OUTPUTS=<拉回的目录> python3.12 -B tests/nsh_candidate/oracle_check.py
# Ran 5 tests in 17.425s
# OK
```

## 4. 打包 APK 并人工走流程

```sh
"$HOME/nsh-k090/target/debug/nsh" package "$PWD/tests/nsh_candidate" --target android --abi x86_64 --run
# ✓ built the Android runtime (9m 19s)
# ✓ built libnsh.so of keex-nsh-slice for x86_64 (3m 16s)
# warn signing with the debug key: pass --keystore for store releases
# ✓ packaged .nsh/out/keex 合成实验.apk (x86_64)
# ✓ launched dev.keex.nshcandidate on emulator-5554
```

APK 38.7 MiB，包名 `dev.keex.nshcandidate`，发布版运行时，**调试密钥签名**，不是发行包。界面内容固定打进 APK，不连开发服务器。

用 `adb shell input` 的点按与按键、`uiautomator dump` 读界面文字、`screencap` 截图，在三个样本上各走一遍：

| 步骤 | 基础库 | 1k | 10k |
| --- | --- | --- | --- |
| 输入合成口令并解锁 | 摘要已加载 | 摘要已加载 | 摘要已加载 |
| 翻页 / 搜索 | 搜索 `Login` 命中“登录 Login” | 下一页、上一页 | 下一页、上一页 |
| 读取单字段 | `synthetic-user` | 空用户名 | 空用户名 |
| 修改单字段 | 单字段已修改 | 单字段已修改 | 单字段已修改 |
| 另存新副本 | 已保存新副本 | 已保存新副本 | 已保存新副本 |
| 锁库 / 切库后旧句柄 | 旧句柄已拒绝，口令与字段清空 | 切库旧句柄已拒绝 | 切库旧句柄已拒绝 |

副本落在应用私有目录 `files/nsh/dev.keex.nshcandidate/outputs/`（目录权限 700）。该 APK 不可调试，`run-as` 被拒绝；借模拟器 `userdebug` 镜像的 `adb root` 拉回三份副本，oracle 5/5 通过。应用的 `files` 目录下除这些输出外没有其他文件。

第一次走 1k / 10k 时采集脚本多点了一次“修改单字段”，副本里多出一条历史，oracle 以 `unexpected semantic changes: 1` 拒绝。修正脚本、重启应用后重走，oracle 通过。这是采集脚本的错误，不是应用缺陷；记录在此是因为它实际发生过。

第 3 节的开发宿主运行时，`output_dir()` 的条件写的是 Android 和 iOS 都走私有目录；之后收窄为只有 Android（iOS 未验证）。收窄后清空应用数据、重新打包安装，三个样本的人工流程和 oracle（5/5）用最终代码重跑通过，上表和第 5 节的 APK 数字来自这次重跑。开发宿主的 6 项测试没有用最终代码重跑：重建另外两个 ABI 需要约 30 GiB，本机磁盘不够。两者在 Android 上编译出的分支相同。

## 5. 计时（单次，不是门槛）

| 来源 | 1k | 10k |
| --- | ---: | ---: |
| 开发宿主（debug），翻页核心 `core_ms` | 0.496 | 0.331 |
| 开发宿主（debug），翻页桥接 `bridge_ms` | 4 | 3 |
| 开发宿主（debug），点按到新页可见 | 470 ms | 373 ms |
| 打包 APK（release），翻页核心 `core_ms` | 1.222 | 1.363 |
| 打包 APK（release），翻页桥接 `bridge_ms` | 6 | 8 |
| 打包 APK（release），解锁到界面出现“摘要已加载” | ≤ 2.1 s | ≤ 2.2 s |

解锁一行是 adb 轮询得到的上限，轮询本身每轮约 1.5–2 s，不能当作解锁耗时。模拟器跑在虚拟机的 KVM 上，软件渲染，数字不能外推到真机。

## 6. 观察到的问题（未修复，留给 K092 及界面实现）

- **APK 声明了 `android.permission.INTERNET`**，尽管 `nsh.json` 是 `"capabilities": {}`。应用内 `network` 请求被 NSH 拒绝（`Denied.test.tsx` 在设备上通过），但系统层面的联网权限仍在清单里。
- **清单没有设置 `allowBackup`**，按系统默认允许备份；另存的密文副本在应用数据目录内，可能进入系统备份。
- **窗口没有 `FLAG_SECURE`**（`dumpsys window` 无 SECURE 标志）：截图、录屏和最近任务缩略图可以看到界面内容。
- **口令框短暂明文显示最后一个字符**（Android 默认行为，见截图）；`uiautomator` 把该输入框标为 `password=true`。
- **标题与状态栏重叠**；软键盘弹出时遮住下半页和底部导航。
- **可访问性**：可点按的控件在无障碍树里是没有角色的 `ViewGroup`，文字在子节点上；输入框只有占位文字，没有独立名称。未用 TalkBack 实际朗读。
- 打包 APK 只导出启动 Activity；`FilesProvider` 未导出；清单里没有开发 Activity。`minSdkVersion` 26，`targetSdkVersion` 35。

## 7. 做了 / 没做 / BLOCKED

做了：SDK/NDK/模拟器用户级安装；开发宿主上 6 项 TSX 测试；打包 APK 的三样本人工流程与截图；两条路径的副本 oracle 对照；清单与窗口标志检查；中文界面显示。2026-12-01 补充真实中文组字、大字体操作和 TalkBack 关键控件实际朗读，范围见第 10 节；2026-12-07 补充两档字体与 TalkBack 同时启用的五导航、列表、编辑和锁库分段操作，见第 11 节；模拟宽屏与实际分屏中的布局、列表、编辑、锁库及旧句柄拒绝见第 12 节。

没做：
- TalkBack 焦点检查发现重复停靠，仍未通过，见第 10 节；不能以无障碍树有名称代替实际朗读和焦点验收。
- 真实平板、未覆盖的多窗口组合、完整读屏辅助操作与中文语音质量复核。模拟器改尺寸及分屏见第 12 节；深色模式、横屏的既有结果见第 9 节，不是本轮重新验证。
- 后台 / 锁屏 / 进程被杀后的会话撤销，最近任务快照内容（K092）。
- ARM ABI 的运行（`arm64-v8a`、`armeabi-v7a` 的开发宿主库已构建，没有在 ARM 设备上运行）。
- 宿主 `setGrantedCapabilities("{}")` 接线。打包 APK 用的是 NSH 自带的 `AppActivity`，没有 keex 自己的宿主代码。
- Kotlin 凭据扩展 / 自动填充服务（K007 范围，本切片不涉及）。

BLOCKED：
- Android 真机：没有设备。解除条件：提供可 adb 连接的真机，或允许使用设备云。
- 发行签名与安装验证：没有 release keystore。解除条件：提供测试用 keystore 与签名流程决定。
- 独立安全复核：需要独立审查者。

## 8. 证据文件

本机日志在 `~/k090-logs/`：`k091-android-all.log`（6 项测试）、`k091-android-package*.log`、`k091-android-apk-oracle.log`、`android-sdk-install.log`、`emulator.log`；截图在 `~/k090-logs/android-shots/`，关键截图附在 PR。日志和截图不入库。

## 9. 界面重做后的复验（2026-11-22）

实验页按 `adr/design/zh-CN/styles.css` 的深浅两套语义色重做（`theme.ts`、`ui.tsx`、`App.tsx`、`VaultPanel.tsx`）：卡片分组、分段样本选择、主次按钮、条目行、弱化的“实验检查”区。Rust 接口、会话逻辑、测试文件和全部 `testID` 未改；按钮文案改短，状态文本不变。

同一模拟器（API 35，x86_64，调试密钥 APK）上实际运行：

- 人工流程（真实触摸和按键）：基础库解锁、搜索、读取、修改、另存、锁库后旧句柄拒绝；一千条和一万条各自解锁、翻页往返、无匹配搜索、读取、修改、另存、切库旧句柄拒绝。全部通过。
- 三份副本用 `adb root` 拉回后 `oracle_check.py`：5 项通过。
- 主机：Rust 5/5，`nsh test` 11/11，主机副本 oracle 5/5，`scripts/check.py` 通过，秘密扫描测试 90 项通过。

第 6 节里本次处理掉的两项（仅在此模拟器上确认）：

- 标题不再与状态栏重叠：标题栏固定在安全区内，内容在其下滚动。软键盘弹出时聚焦的输入框保持可见；底部导航仍被键盘盖住。
- 无障碍树：按钮为 `android.widget.Button` 并带名称，三个输入框有独立名称（口令、搜索标题、用户名），导航和样本选择暴露选中状态。

另确认：跟随系统深浅色切换；横屏（宽 ≥ 760）切到同顺序侧栏。

当时没做：改样式后没有重跑 `nsh test --target android`（开发宿主）；TalkBack 实际朗读、大字体、平板、iOS / macOS / Windows 上的新样式均未验证。TalkBack 和大字体的后续结果见第 10 节，不回写成当时已通过。第 6 节其余安全问题和第 7 节的真机、发行签名、独立复核 BLOCKED 不变。

## 10. 中文组字、大字体与 TalkBack 增量（2026-12-01）

### 环境恢复与范围

基于 `12250b7`，无产品代码修改。仅保留一个 `keex35`，冷启动恢复后 `service check activity` 和 `service check input_method` 均返回 `found`，结束时再次确认正常。没有 wipe-data，没有安装外部输入法或读屏 APK；使用镜像预装的 Gboard `14.2.09.629370537-preload-x86_64`、TalkBack `15.0.0.639625893` 和 Google TTS `googletts.google-speech-apk_20240319.00_p0.617183227`。Gboard 增加“中文（简体）/拼音”。

重新打包、安装的仍是 `dev.keex.nshcandidate` / NSH `AppActivity`，不是 K092 实验宿主。NSH 固定提交仍为 `2f51d8611677c8a6bbad937b39756e8d0cc45350`。设备上已安装 APK 的 SHA-256 为 `d34cd15fd11e3d15d644c153dde56f034ce7938d932bd9aa31eb714f895e9590`；调试密钥签名，不能计为发行包。第 6 节的默认宿主安全限制不因本轮输入/布局检查而解除。

### 逐项结果

| 项目 | 结果 | 实际操作与观察 |
| --- | --- | --- |
| 中文输入法实际组字 | 通过（模拟器） | 解锁基础合成库，在搜索框用拼音软键盘逐键输入 `hecheng`，出现带下划线的 `he cheng` 预编辑文本及“合成、合称、和、喝、合、何”候选；点“合成”完成提交，再搜索，命中“合成未来字段”“合成服务账户”。不是 `adb input text` 注入汉字。截图 `17`、`18`、`19`。 |
| 大字体布局与操作 | 通过（已测流程） | 系统 `font_scale=2.0`，Android 当前 configuration 同为 `2.0`。实测锁库页、解锁、`Login` 搜索、翻页、滚动到编辑区、读取、修改、重新读取、输入合成口令后另存、验证/设置导航。重新读取精确得到 `largefont-synthetic`，另存显示“已保存新副本”。标题“密码”、L0 提示及“另存副本”发生换行，卡片变高；所测控件未观察到越界或阻断。软键盘打开时仍覆盖底部导航，需要先收起键盘；不宣称键盘下所有导航可见。截图 `20`–`25`、`30`–`36`。 |
| TalkBack 实际朗读 | 通过（关键控件有声） | 恢复字体 `1.0`，启用预装 TalkBack，确认 spoken service 已绑定。录制模拟器实际音频；可辨认口令/搜索编辑框、解锁、另存副本、锁库、读取、修改等名称读音，以及 `password`、`edit box`、`button`、`Double tap to activate`、选中导航提示。不是用节点文本或音轨活动代替实际语音。系统为英语区域，名称与英语角色提示混读；不将自动转写当作中文发音质量或人工可用性复核。 |
| TalkBack 焦点顺序 | **失败，未修复** | 用模拟器硬件触摸右划，能从顶部搜索/新增、样本选择、口令区进入搜索、翻页、用户名、读取/修改、实验检查，再到“密码→验证→证件→金融→设置”；“设置”左划回“金融”也可达。但用户名输入区出现容器、内部编辑框两个连续停靠，不能因为其余顺序可达就给整体通过。`54-talkback-reader-00.png` 与 `01.png` 分别显示外层和内层焦点框；复核树结构见下文。 |

大字体另存只检查交互和成功提示，本轮未重新拉取副本做 oracle；不将第 4/9 节历史 oracle 数字当成本轮结果。TalkBack 主要覆盖锁库页关键控件、滚动与五导航焦点，当时未完成仅靠读屏的解锁/编辑/保存全流程，也未验证大字体与 TalkBack 同时启用、横屏/平板组合。后续联合切片见第 11 节，仍不抵扣纯读屏全流程或平板验收。

### 焦点失败与未完成的修复

实际树中 `resource-id=field` 是 `android.widget.FrameLayout`，`content-desc=用户名`、`focusable=false`；其内部 `android.widget.EditText` 可聚焦，但 `content-desc` 为空、占位为“读取后可编辑”。口令与搜索输入框也有相同的“有名称容器 + 内部 EditText”结构；本轮明确留下双停靠截图的是用户名框。不能把外层名称存在写成原生编辑框命名和读屏均已验收。

这与固定 NSH Android 的包装结构一致：上游 `crates/nsh-platform-android/java/com/longbridge/nsh/Mounter.java` 为 input 创建 `InputBox`；`InputBox.java` 是含 `EditText` 的 `FrameLayout`，`A11y.apply()` 在 label 非空时给传入的 view 设置 `IMPORTANT_FOR_ACCESSIBILITY_YES` 和 content description。keex 的 `VaultPanel.tsx` 已向 `nsh/base` 的 `Input` 传入 `accessibilityLabel`。本轮没有找到已验证的 TSX 入口可只改内部原生编辑框名称并去掉容器停靠；**尚未完成最小修复**。没有用删除名称、隐藏整个输入框或放宽判定来掩盖问题，也未擅自改动仓库外的固定 NSH 源码/版本。下一步需明确 NSH 输入框语义映射的修复边界，单独提交修复后重测实际组字、TalkBack 命名/双向焦点、编辑值和 masked 口令；不把这里记录为 resolved。

采集方法也留有反例：`adb shell input swipe` 的 16 次尝试没有推进 TalkBack 焦点，未计通过；改用 `adb emu event mouse` 的**像素坐标**硬件触摸后，才获得焦点移动、自动滚动和实际语音。早期 Tab 及手势日志中的 `audio_seen` 包含 TalkBack 提示音，不能作为逐项朗读通过计数；最终辅助等待只观察 Google TTS 的 AudioTrack，结论仍以录音为准。模拟器启动仍有 ``Could not init `pa' audio driver`` 警告，已尝试音频后端配置，未消除；实际录制到非静音的语音，不将警告静默抹去。

### 复现与证据索引

从仓库根按第 4 节重新打包，使用公开合成口令 `keex-synthetic-V41-VAULT`，不要打开真实库。下面的设置修改只用于合成测试模拟器；先确认仅一个模拟器在线。Gboard 的中文语言选择、软键盘逐键组字和候选提交需实际触摸，直接送字符串不能替代。

```sh
adb devices
adb -s emulator-5554 shell service check activity
adb -s emulator-5554 shell service check input_method
adb -s emulator-5554 shell ime list -s
adb -s emulator-5554 shell settings put system font_scale 2.0
adb -s emulator-5554 shell am force-stop dev.keex.nshcandidate
adb -s emulator-5554 shell monkey -p dev.keex.nshcandidate -c android.intent.category.LAUNCHER 1
# 按表走大字体流程后，恢复字号，再单独检查读屏。
adb -s emulator-5554 shell settings put system font_scale 1.0
adb -s emulator-5554 shell settings put secure enabled_accessibility_services com.google.android.marvin.talkback/com.google.android.marvin.talkback.TalkBackService
adb -s emulator-5554 shell settings put secure accessibility_enabled 1
adb -s emulator-5554 shell dumpsys accessibility
```

TalkBack“下一项”的硬件手势复现（1080×2400 基线；反向交换横坐标）。每次等待真实语音结束再继续；焦点检查前后不要插入会暂时抑制无障碍服务的 UIAutomator dump：

```sh
# EVIDENCE_DIR 指向执行者事先建立的仓库外合成证据目录。
EVIDENCE_DIR="${EVIDENCE_DIR:?请先设置证据输出目录}"
adb -s emulator-5554 emu screenrecord start --time-limit 180 --size 540x1200 "$EVIDENCE_DIR/talkback-synthetic.webm"
python3.12 -B - <<'PY'
import subprocess, time
for i in range(9):
    x = int(250 + 600 * min(i, 7) / 7)
    subprocess.run(["adb", "-s", "emulator-5554", "emu", "event", "mouse",
                    str(x), "1200", "0", "0" if i == 8 else "1"], check=True)
    time.sleep(0.04)
PY
```

实际听完本项语音后，再截图并停止录制；录音/截图只允许公开合成内容：

```sh
adb -s emulator-5554 emu screenrecord screenshot "$EVIDENCE_DIR/talkback-synthetic.png"
adb -s emulator-5554 emu screenrecord stop
```

沿用第 8 节的仓库外证据根；本轮截图子目录为 `android-shots/k091-accessibility-20261201/`，音视频及树为 `k091-accessibility/`，不入库。除表中编号外，`57-talkback-reader-upper-00`–`17`、`58-talkback-reader-final-00`–`15` 为实际硬件右划序列；`61-talkback-settings.png` 和 `62-talkback-finance-reverse.png` 验证导航正/反向。以下 SHA-256 固定关键证据，避免把历史截图或纯节点输出冒充本轮实测：

| 文件 | SHA-256 |
| --- | --- |
| `17-pinyin-hecheng-preedit.png` | `f08d89c9ab4c090ee0f63edac0c7151eb4bac4b68a7e436d75bc4ba16df85703` |
| `18-pinyin-committed.png` | `0c7ff7164ed745b94562539ffe2797e809cf32a91ed3afb68c542d444996be08` |
| `31-font200-edit-reread.png` | `73236404d5fcfa1c4bcc0696520b8d69a627169004a4e5a35ae64a962ed5da0c` |
| `34-font200-save-with-password.png` | `dc0a66408128c2516b2857ac8b9e9955fe0f7d9c945181f739469c78fa8d6a38` |
| `54-talkback-reader-00.png` | `448a0cce0db3d9ad62cce9e8bf34ea1ff2106feb6091bac9aa168dc7318e97b2` |
| `54-talkback-reader-01.png` | `7bac8a553acfbdd924318098b4df933e0fd02a3f58f5598d0a0600b7cb16fc27` |
| `61-talkback-settings.png` | `c228489443631454f45591707de8923d212639eca3ccede333fea5cc78fbba8d` |
| `talkback-reader-upper.webm` | `cc50a306a3f4b40109d9d5ecf38bb1795a588cc9080c8455c84fc00391075e06` |
| `talkback-reader-final.webm` | `7ce78c65e119f3d0db6f1bd1aeb2f381b608aca596008e705acf55a5754549b0` |
| `talkback-navigation.webm` | `e795fa650ec4f63bd376cb35f3fd2937a17303bb81587d8e29d7bccae37edabb` |
| `talkback-ui.xml` | `649c8e79ab44d90a546bfc6bc8013134b4e5851bdd327f7cfbea5751cba55b78` |

本轮未改产品代码、未新增依赖，未重跑 Rust/NSH 功能套件、三样本或性能矩阵。文档门禁使用 `python3.12 -B scripts/check.py`、`python3.12 -B tests/secret_scan/scan.py`（完整 index）及变更文档链接/路径检查。K091 继续 DOING；writer、真实数据、真机、发行签名及独立安全复核门禁均不变。

## 11. 大字体与 TalkBack 联合切片（2026-12-07）

### 基线与方法

从 `b2499c10381b395464dd1bdef5d4089f7e0dea77` 新建本地分支 `devin/1796610874-k091-android-a11y`，仅用现有 `tests/nsh_candidate`，未改 NSH `2f51d861`、实验页或 Rust。用已有工具链重新打包、安装当前基线，不沿用第 10 节旧 APK：

```sh
. ~/android-env.sh
df -h ~
CARGO_PROFILE_DEV_DEBUG=0 "$HOME/nsh-k090/target/debug/nsh" package tests/nsh_candidate --target android --abi x86_64 \
  --out "$HOME/k090-logs/k091-large-talkback/current" --run
```

实际 CLI 为 `~/nsh-k090/target/debug/nsh`；APK SHA-256 为 `925c755c4267640c30212ff81fb27bf86aeed350377f82e679fdc1f7021a707d`。仍是 debug key、自带 AppActivity；不抵扣第 7 节宿主 capability 接线缺口。构建前磁盘约 7.9G，结束约 7.0G，未创建新 AVD、未删缓存或两个既有软链接。未合入 PR #18 后续的独立宿主修订。

同一 `keex35`，竖屏、1080×2400、API 35、预装 TalkBack/TTS，分别设置 `font_scale=1.3`、`2.0`，每段交互前确认 TalkBack bound、touch exploration。按硬件鼠标触摸探索、左右划、框外双击激活；公开合成口令和 ASCII 编辑值由 ADB 输入，Ctrl+A/Del 辅助替换，收起 IME 后继续。不是盲测，也不是完全靠 TalkBack 软键盘输入的连续流程。

UIAutomator 导树会暂时停启 TalkBack，因此树只在分段边界导出，后续等待服务/语音稳定并重新触摸定位；五导航连续左右划序列中不插导树。停启播报、编辑提示、重定位不计成额外控件停靠。早期辅助脚本遇到组件名/日志 tag 寻址错误、导树后回焦口令，以及错误假定首条用户名非空/离屏状态文字可见，均修正采集后分段续测，不记成产品失败。2.0 的上一页与后续编辑使用 `resume-list` / `finish` 段，未声称不中断完成。`dumpsys activity top` 尾部有 `DUMP TIMEOUT (10000ms) EXPIRED`，字号配置转储可见 Launcher 的 1.3/2.0；不将超时区段冒充候选 Activity 完整配置。截图也呈现实际字号变化。

### 结果

| 场景 | 1.3 与 2.0 的实际结果 |
| --- | --- |
| 五导航 | 两档均连续右划“密码→验证→证件→金融→设置”，左划逆序；每个方向 5 个不同导航停靠（共享端点），无导航重复站。实际朗读如 `selected. 密码. tab`、`验证. tab`、`设置. tab`。另分别激活四个非密码页，树中对应 `tab-N selected=true`，再返回密码页。 |
| 解锁与列表 | 合成口令解锁，授权显示“已解锁”。两条摘要各 1 个按钮停靠；实际名称分别为 1.3 的“查看合成循环甲的详情”“查看OTP KeePass 2.x 原生格式的详情”，2.0 的“查看合成未来版本的详情”“查看合成订阅2的详情”。下一页改变摘要，再回上一页；保存前后树/截图，不以发出手势命令代替结果。 |
| 字段编辑 | 从分页区右划，依次“首条用户名”标题、`field` 名称站“用户名”、内部 EditText“读取后可编辑. Edit box”、读取按钮。读取后，分别替换为 `font130-synthetic` / `font200-synthetic`，激活“修改”；清空编辑框后重新“读取”，精确返回对应新值。证明不是仅把输入文字留在 UI。首条原用户名为空属于合成数据的有效结果。 |
| 锁库 | 两档均反向遍历到单站 `锁库. Button` 并双击，实际状态改为“已锁库 / 授权：已锁库”，摘要消失；继续到用户名编辑站，值清空、重新呈现 hint。保存状态树、清空后树及实际朗读；本切片不重新证明 K092 的宿主撤权/旧句柄或密码学门禁。 |
| 布局与已知缺陷 | 所测操作没有新增阻断；2.0 的“密码”、L0 提示、另存副本和实验检查按钮换行，需滚动到字段；IME 收起后再继续，不声称键盘下导航全可见。用户名、搜索框仍为名称与编辑分离；这是已登记 K107，不算新失败，也不算通过读屏命名验收。 |

本页两档实际用户名名称站均为 `android.widget.FrameLayout`、`resource-id=field`、description=用户名，焦点日志 `importantForAccessibility=true`；内部 `android.widget.EditText` 无 resource-id、description=null，text=读取后可编辑。1.3 空值序列两站 bounds 分别为 `[81,1959][999,2074]` / `[116,1961][965,2072]`；2.0 续测时为 `[81,1242][999,1358]` / `[116,1245][965,1355]`，位置差含滚动，不当字号尺寸对照。与 K107 极简页默认名称站是全屏祖先不同，此复杂页面实测停在包装层；未据此改写 K107 结论。

### 证据与范围

仓库外目录：`~/k090-logs/k091-large-talkback/`。`drive.py`、`setup.py`、`summarize.py` 保留采集方法；`font130-*` / `font200-*` 为截图、XML、驱动记录、配置和原始 logcat；`*-speech-focus.json`、`summary.json` 将每个标记的焦点类名/ID/bounds/名称/重要性与实际 Speaking fragment 关联。手势后应用朗读有 TTS 成功调用及完成回调；`TalkBack on/off` 属服务生命周期，不作应用站点或语音质量证据。未验听中文语音质量，未录制新的音轨。

关键文件 SHA-256（其余见目录内 `SHA256SUMS`）：

| 文件 | SHA-256 |
| --- | --- |
| `font130-reread-result.png` | `901ee61d4f09678ccc101982f2ecc68306f69e0d5470727cdfaf220f2436bf6a` |
| `font130-locked-field.xml` | `22792abceabda7cf3f091a4dc682add8b49fde30ba5b2dfc6d85ef6a9cc0d531` |
| `font130-nav-logcat.txt` | `3d6f7f61495309d4023b5459ee3a560a39059a8834f5772a99eac19426de9258` |
| `font130-flow-logcat.txt` | `eaa6dd7851b3772f0b6918a9d7669ee363c7fe0b82fc398ad877ee0a9b6999e7` |
| `font200-reread-result.png` | `4474ff646df39edf1acd9113164055ca71b6ef086011c134b5333c6de873f81b` |
| `font200-locked-field.xml` | `3d82f930be0a792d447837a46bfaa2800cb2c2c45cdd1e35257e3621d5e6f2cf` |
| `font200-nav-logcat.txt` | `88cc9e5deca003359c573ede1470afa1e1b6bae55fae881e4d64c03ad85a9fa9` |
| `font200-flow-logcat.txt` | `a54c88ccdf7c7ed8363d3f6eaa236a5454110f6ea7bf558db1eb3b956f86fe4b` |

结束时恢复 `font_scale=1.0`、TalkBack 原偏好与非 root adbd，确认服务 bound、touch exploration，记录 `restoration.log`。未另存、未拉副本跑 oracle、未覆盖 1k/10k、中文 IME 联合读屏、横屏/平板/分屏、真机或发行签名；未重跑 Android 自动测试或 Rust/NSH 功能套件。联合切片补证不等于 K091 完整通过；K091 DOING、K107 TODO，writer/真实库写入/独立复核门禁不变。

## 12. 模拟宽屏与分屏切片（2026-12-07）

### 方法与窗口证据

同一分支 `devin/1796610874-k091-android-a11y`、基线 `d2a0795`，使用既有 keex35（API 35、x86_64）。**模拟器改尺寸，不是真平板。** 沿用第 11 节 APK，核对设备已安装 `base.apk` 的 SHA-256 仍为 `925c755c4267640c30212ff81fb27bf86aeed350377f82e679fdc1f7021a707d`；未改候选页、NSH 或 Rust，未重新构建。开始 `df -h` 可用 7.0G，未新建 AVD、安装工具链、删缓存、删两个软链接或 NSH CLI。

先保存原始 size/density（1080×2400 / 420dpi）、字体（1.0）及启用的无障碍服务。此切片临时关闭 TalkBack，用 ADB 点击、滚动与 ASCII 合成输入，收起 IME 后继续；不增加读屏顺序或语音验收结论。TalkBack 偏好文件未改，K107 双停靠未修复。

```sh
. ~/android-env.sh
adb -s emulator-5554 shell wm size 1600x2560
adb -s emulator-5554 shell wm density 240
# 全屏 configuration: w1067dp h1707dp；改窄后 w667dp h1067dp
adb -s emulator-5554 shell wm size 1000x1600
adb -s emulator-5554 shell wm size 1600x2560
adb -s emulator-5554 shell am start --windowingMode 5 -n dev.keex.nshcandidate/com.longbridge.nsh.AppActivity
```

freeform 请求未生效：输出 `Warning: Activity not started, intent has been delivered to currently running top-most instance.`，任务仍为 `mode=fullscreen`，不计 freeform 通过。早期误用 `--activity-new-task` 得到 `java.lang.IllegalArgumentException: Unknown option: --activity-new-task`，移除该参数后才作上述有效请求。

随后使用系统自带 WMShell 分屏命令。先打开 Android Settings，再启动候选页，从 `dumpsys activity activities` 读取当前任务 ID（最终有效段为 669），执行：

```sh
adb -s emulator-5554 shell am start -a android.settings.SETTINGS
adb -s emulator-5554 shell am start -n dev.keex.nshcandidate/com.longbridge.nsh.AppActivity
adb -s emulator-5554 shell dumpsys activity service com.android.systemui/.SystemUIService WMShell splitscreen moveToSideStage 669 1
```

**实际分屏成功**：最终截图同时显示上半屏 Android Settings、下半屏 keex；候选任务为 `mode=multi-window`，`CurrentConfiguration` 的 bounds 为 `Rect(0, 1288 - 1600, 2560)`，w1067dp / h848dp。继续 `wm size 1000x1600` 后仍为 multi-window，bounds 变为 `Rect(0, 808 - 1000, 1600)`，w667dp / h528dp。不是用普通全屏截图或 `am start` 返回成功冒充分屏。

### 结果

| 场景 | 实际结果 |
| --- | --- |
| 宽屏及导航 | w1067dp 全屏呈现侧栏，五项自上而下为“密码、验证、证件、金融、设置”，分别激活并核对 `selected=true`。全屏改到 w667dp 后回到底部同序导航，改回 w1067dp 又为侧栏；已解锁状态、Login 摘要和 `wide-synthetic` 保留。最终恢复原手机尺寸也回到底栏。 |
| 列表 | 宽屏全屏与 w1067dp 分屏均实际解锁，显示两条摘要，下一页内容改变，再回上一页；搜索定位“登录 Login”。w667dp 分屏另验搜索列表和该条目的字段读写，未在该窄窗重复分页。 |
| 字段编辑 | 三段分别把用户名改为 `wide-synthetic`、`multi-live-synthetic`、`multi-narrow-live-synthetic`；点击修改后清空编辑框，再读取精确返回新值，不只是 UI 留字。窄分屏需在内容区滚动到字段，底栏固定；未宣称 IME 展开时所有控件同时可见。 |
| 锁库与撤权 | 三段均实际点击普通“锁库”，状态改为已锁库，摘要清除，字段恢复 hint。另重新解锁，用现有“锁库后旧句柄”控件先保留当前 ticket/entry，再调用同一 `lock()`，随后以旧 ticket 读取 UserName；实际返回对应 `STALE_SESSION` 的“旧句柄已拒绝”，授权仍为已锁库。不是只遮 UI；只验证字段读取撤权，不扩展为所有宿主/签名/剪贴板门禁通过。 |
| 分屏改尺寸 | w1067dp 分屏为侧栏，改到 w667dp 分屏后为底栏；在改窄后的实际窗口完成搜索、编辑、清空重读、锁库与旧句柄拒绝。Settings 仅作为分屏伴随应用，未修改其设置。 |

采集有分段续测：早期辅助脚本空参数转义、误用仅 `controls` 模式存在的探针、过期任务 ID/前台定位、24px 状态行过滤及窄窗反向滚动寻址均已修正；保留失败日志，不算产品失败，也不以发出命令代替结果。最终有效记录为 `wide-*`（撤权见 `wide-revoke-drive.log`）、`multi-live-*`（撤权续测见 `multi-final.log`）、`multi-narrow-live-*`（撤权续测见 `multi-narrow-revoke.log`）。

### 证据、恢复与限制

全部采集保存于 `~/k090-logs/k091-tablet/`：`drive.py` / `restore.py`、`original-settings.json`、`installed-apk-sha256.txt`、每阶段 `.xml` / `.png` / `*-windows.txt` / `*-configuration.txt` / `*-logcat.txt`、命令输出及驱动日志，摘要为 `summary.json`，全目录校验见 `SHA256SUMS`。配置判断使用候选 Activity 的 CurrentConfiguration，不把 `am get-config` 的全显示尺寸当作分屏窗口尺寸。

已目视复核 `wide-reread-result.png`、`resized-narrow.png`、`multi-live-reread-result.png`、`multi-live-revoked.png`、`multi-narrow-live-reread-result.png`、`multi-narrow-live-revoked.png`、`phone-restored.png`：侧栏/底栏、上下分屏、编辑结果与已锁库状态符合所述；短窗通过滚动访问内容，不声称所有卡片同屏展示。

结束用 WMShell `exitSplitScreen 669` 退出分屏，执行 `wm size reset` / `wm density reset`，恢复原字体与无障碍服务启用值，确认 1080×2400 / 420dpi、font_scale=1.0、TalkBack bound、touch exploration、非 root adbd；见 `restoration.log`。未改变 TalkBack 其他偏好。

仅补充模拟器 L0 基础库操作；freeform 未成功，未验真平板/折叠屏、其他比例/方向/密度、1100dp 双列断点、1k/10k、多窗口与大字体/TalkBack 联合、另存/oracle、真机、发行包或独立安全复核，未重跑 Rust/NSH/Android 自动测试。K091 DOING、K107 TODO，生产 writer 与真实库写入门禁保持关闭。

## 13. 1100dp 双列断点与分屏切片（2026-12-07）

### 基线与方法

补充第 12 节当时未验的 1100dp 双列分支。仍用 keex35（API 35 / x86_64）与现有 `dev.keex.nshcandidate`，沿用并核对已安装 APK 的 SHA-256 `925c755c4267640c30212ff81fb27bf86aeed350377f82e679fdc1f7021a707d`；未重新构建、未改 UI/NSH、未新建 AVD 或安装工具链。磁盘先检查余量 6.8G，结束约 6.7G；CLI 和两个缓存软链接均保留。

源码已有实现，而非本轮补 UI：`theme.ts` 以 `windowSize().width >= 1100` 设置 `columns`，`App.tsx` 传给 `VaultPanel`，后者以 `props.columns` 切换 row/column 及两侧 flex。实测不是只读源码判定：在 240dpi 下将 `wm size` 从 `1600x2560` 改为 `1680x2560`，全屏从 w1067dp 跨至 w1120dp；随后用 WMShell 将候选 task 670 与 Android Settings 上下分屏，再在分屏中从 w1120dp 改回 w1067dp。四档均导出候选 Activity 的 CurrentConfiguration、任务模式、树、截图和 logcat。`am get-config` 只作显示配置记录，不用它冒充候选分屏窗口。

**模拟器改尺寸，不是真平板。** 全程只用 L0 基础合成库、系统字体 1.0；临时关闭 TalkBack 以做尺寸/触控检查，结束恢复原值。这不是读屏/大字体联合验收，K107 双停靠未修复。

### 布局与操作结果

| 场景 / 证据前缀 | 候选窗口配置 | 实际布局 |
| --- | --- | --- |
| 全屏 `full1067` | w1067dp / h1707dp，fullscreen | 单列，用户名卡位于库/摘要卡下方 |
| 全屏 `full1120` | w1120dp / h1707dp，fullscreen | 双列：左列密码库与条目摘要，右列首条用户名与实验检查 |
| 分屏 `split1120` | w1120dp / h848dp，multi-window；bounds `Rect(0, 1288 - 1680, 2560)` | 保持上述双列，上方为 Android Settings |
| 分屏改窄 `split1067` | w1067dp / h848dp，multi-window；bounds `Rect(0, 1288 - 1600, 2560)` | 回到单列，上方仍为 Android Settings |

四档侧栏均按“密码、验证、证件、金融、设置”从上到下排列。双列不只根据类名或窗口宽度推断：例如全屏 w1120dp 的摘要列表 x=359–953，用户名框 x=1028–1622；w1067dp 两者同为 x=359–1542，用户名框位于列表下方。分屏中的相同几何关系见 `*-geometry.json` 与对应 XML。UIAutomator bounds 使用改尺寸后的逻辑坐标；模拟器截图保留原画布及黑边，不直接据截图像素推导 dp。

每档均完成：

- 解锁后出现摘要，下一页改变摘要；回到上一页，搜索 `Login` 命中对应摘要。
- 读取首条用户名 `synthetic-user`，修改为该档 `<前缀>-synthetic`；清空编辑框后显示 hint，再读取精确返回合成新值。四档分别为 `full1067-synthetic`、`full1120-synthetic`、`split1120-synthetic`、`split1067-synthetic`。
- 普通锁库后显示“授权：已锁库”，摘要消失、用户名恢复“读取后可编辑”hint；另行重新解锁后使用现有“锁库后旧句柄”控件，内部锁库后的旧 ticket 读取返回 `STALE_SESSION` 对应的“旧句柄已拒绝”，摘要与字段再次清除。

因此本次两档跨断点、全屏/实际分屏中的单双列切换及四段操作**通过**，不是“未实现”。仅验证密码页现有库/摘要与用户名实验面板，不扩大为详情/全局搜索等所有页面的双列验收。窄分屏实验卡靠近底部，恢复手机后的页面仍保留滚动位置，不宣称全部内容始终同屏可见或已测 IME 下完整布局。

### 证据、恢复与限制

原始采集在 `~/k090-logs/k091-1100dp/`：`run.py`、复用的 `tablet_drive.py`、`verify.py`、原设置与 APK 哈希、每档 `*-layout` / `*-page-next` / `*-searched` / `*-reread-result` / `*-locked` / `*-revoked` 的截图、XML、窗口配置及 logcat；`summary.json` 汇总四档结果。`SHA256SUMS` 校验 375 个文件，清单自身 SHA-256 为 `d95a7476675cf366dbbfcbadc011b21be0cbe690cc3e3ad5824a682beca2e028`。

已目视复核四档 `*-reread-result.png`、`split1120-revoked.png`、`split1067-revoked.png` 与 `restored-phone.png`：单双列、侧栏同序、上下分屏、合成值和锁库清空与上述一致。分屏驱动首次未取到候选 top-resumed task ID 即退出，尚未下发分屏命令；等待实际 resumed 状态后完成续测。首轮错误及续测日志均保留为 `split-drive.log` / `split-resume.log`，不把首轮错误计入产品通过结果。

退出分屏并执行 `wm size reset` / `wm density reset`，恢复字号与 TalkBack 服务/启用原值，确认 1080×2400 / 420dpi、font_scale=1.0、TalkBack bound、touch exploration 与非 root adbd；恢复后底栏同序、库已锁，见 `restoration.log`。未修改其他 TalkBack 偏好。

本轮取断点两侧的 1067/1120dp，不声称验证精确 1100dp 像素边界、其他方向/比例/密度、左右分屏或 freeform；未验 1k/10k、中文 IME/大字体/TalkBack 联合、真平板/真机、另存/oracle、发行签名或独立复核。仅文档收录本次实测，未改候选代码、未重跑 Rust/NSH/Android 自动测试；K091 DOING、K107 TODO，生产 writer/真实库写入门禁不变。

## 14. Android 键盘导航切片（2026-12-07）

**本轮键盘验收不通过，未修 UI 或 NSH。** 数据操作与撤权能够通过按键完成，但焦点可见性与详情 Escape 有未通过项，不能以功能状态正确抵扣。

### 环境与方法

沿用同一 keex35、API 35、固定 NSH `2f51d861` 与 §13 的候选 APK（SHA-256 `925c755c4267640c30212ff81fb27bf86aeed350377f82e679fdc1f7021a707d`），未重建。手机为原始 1080×2400 / 420dpi、窗口 w411dp；宽屏以 `wm size 1680x2560` / `wm density 240` 得到 w1120dp，显示同序侧栏与双列。**模拟器改尺寸，不是真平板或外接实体键盘验收。**

临时关闭 TalkBack 启用值，单独检查 Android 键盘输入焦点，不把 `focused=true` 当成 `accessibility-focused` 或实际朗读。使用 `adb shell input keyevent KEYCODE_TAB`、`keycombination KEYCODE_SHIFT_LEFT KEYCODE_TAB`、四向 DPAD、ENTER、SPACE、ESCAPE；文本用 `input text`，选择/清空用 Ctrl+A、DEL。未用触控代替失败的键盘动作。每步保存 PNG、UIAutomator XML、focused 节点的类名/坐标/归属、命令、窗口/配置与 logcat。

### 结果

| 项目 | 手机 w411dp | 宽屏 w1120dp |
| --- | --- | --- |
| 五导航可达与顺序 | Tab 导航子序列为密码→验证→证件→金融→设置；独立无 IME 的 Shift+Tab 为设置→金融→证件→验证→密码 | 同序 Tab；Shift+Tab 逆序五项 |
| 方向键与激活 | RIGHT 顺序到验证/证件/金融/设置，LEFT 返回；另发送 UP/DOWN；逐项 ENTER/SPACE 激活后 selected=true、标题对应 | DOWN 顺序前进，UP 返回；另发送 LEFT/RIGHT；五页激活与选中状态对应 |
| 列表与详情 | 翻页/返回页、摘要 ENTER 打开、搜索 Login 完成；详情 Escape **未关闭**，改用键盘聚焦“返回列表”后 ENTER | 同组操作完成；详情 Escape 同样**未关闭**，使用键盘“关闭详情”返回 |
| 字段修改、清空再读 | 树中精确回读 `phone-keyboard-synthetic`；手机结果图中的字段/读取按钮被 IME 遮挡，不能据此宣称可见性通过 | 精确回读 `wide-keyboard-synthetic`，读取按钮绿色焦点边框可见 |
| 锁库与旧授权 | 普通锁库后授权已锁、摘要消失、字段恢复 hint；重新解锁后 SPACE 激活“锁库后旧句柄”，显示旧句柄已拒绝，再次清空 | 同项完成；该状态分支仅匹配 `STALE_SESSION` |
| 可见焦点 | **不通过**：导航与样本选择器没有可辨焦点；IME 还遮挡部分实际 focused 控件 | **不通过**：导航与样本选择器无可辨焦点；读取/旧句柄按钮有可见焦点，不能代表所有控件通过 |

可复核的未通过项：

- `phone-clean-reverse-04.xml` 中 `tab-1` 为 focused=true，类 `android.view.View`，bounds `[216,2169][432,2321]`；同名截图无 IME、验证仍为普通灰色，只有当前选中的密码为绿色，不能分辨键盘焦点。这排除了“只是软键盘遮挡”的解释。宽屏 `wide-nav-direction-1.xml` 的 `tab-1` bounds `[18,314][281,386]` 同样 focused=true，截图无焦点区分。两档 `*-tab-04` 的一千条选择器也无可辨焦点。
- 手机 `phone-nav-direction-1` 中焦点已到验证，但底栏在 IME 后方；`phone-reread-result` 中读取状态正确，focused 的读取按钮及字段仍被 IME 遮挡。不能用树中存在控件冒充其在屏幕上可见。
- 手机初次 Tab 环记录 25 站，五导航后另有一次空名称全屏 `android.widget.FrameLayout`（空 resource-id，记录的最近有 ID 祖先为 `android:id/content`）；宽屏初始环为 24 站、没有这一次额外停靠。两档进入详情后，实际 focused 均落到这类空名称全屏节点；一次 ESCAPE 后详情仍在，见 `*-detail-opened` / `*-detail-escape`。手机两张详情截图均无 IME，不能一概归因于 IME 吞键。未追定底层根因，也未把键盘返回按钮可用当成 Escape 通过。

未证实永久焦点陷阱。手机首轮驱动在解锁后仍按旧焦点环估算距离，每一步重新决定正反方向，在新增摘要与上一页之间来回，最终报 `KEYBOARD_UNREACHABLE lock`。保留 `drive-v1.py`、`phone-flow.log` 与原 `phone-summary.json` 的失败；仅修仓库外驱动为每次寻焦保持同一方向后，在原运行会话继续用 Tab 到达锁库，完成普通锁库/再解锁/旧授权拒绝，见 `phone-continuation.log`、`phone-completion-summary.json`。这段来回是驱动发送相反命令导致，不登记成产品焦点陷阱，也不把分段采集宣称一次不中断的全流程通过。

### 证据、恢复与限制

证据目录 `~/k090-logs/k091-keyboard/`：`drive.py`、复用辅助驱动、原设置/APK 哈希、`focus.jsonl`、`summary.json`、392 次捕获对应的截图/XML/配置，以及各步 `*-windows.txt.gz` / `*-logcat.txt.gz`。累计文本日志无损 gzip 压缩，未丢弃原有失败记录。`SHA256SUMS` 校验 1979 个文件，清单自身 SHA-256 为 `a8fd7aa0669d42d3cd2cde16f58c35a830c1010410bb83976e2a82a8a4532993`。

已目视复核手机 `phone-tab-04.png`、`phone-nav-direction-1.png`、`phone-clean-reverse-04.png`、`phone-detail-{opened,escape}.png`、`phone-reread-result.png`、`phone-revoked.png`，以及宽屏 `wide-tab-04.png`、`wide-nav-direction-1.png`、`wide-detail-escape.png`、`wide-reread-result.png`、`wide-revoked.png`；焦点缺失/遮挡与数据状态按上述分别记录，未修复失败项。

结束后 `wm size/density reset`，恢复原字号与 TalkBack 服务/启用值，确认 1080×2400 / 420dpi、font_scale=1.0、TalkBack bound、touch exploration、非 root adbd，候选已锁、底栏恢复，见 `restored-phone.png` 与 `restoration.log`。未改其他 TalkBack 偏好。磁盘先查约 6.7G，累计证据一度约 3.5G，压缩后约 641M、磁盘余约 6.0G；未删缓存、两个既有软链接或固定 debug/nsh。

本轮是关闭读屏后的 ADB 键事件切片，不是 TalkBack+键盘联合验收；K107 双停靠保持原登记，不能由此判已修。未验实体键盘、中文组字/大字体/读屏联合、1k/10k、其他端、真机、另存/oracle、发行包或独立复核。K091 DOING、K107 TODO，生产 writer、真实库写入与发行门禁保持关闭。

## 15. 中文 IME 与 TalkBack 联合输入切片（2026-12-07）

### 环境与方法

同一 keex35 / API 35，沿用 §14 的候选 APK，重新核对 SHA-256 仍为 `925c755c4267640c30212ff81fb27bf86aeed350377f82e679fdc1f7021a707d`。使用已预装、已启用的 Gboard 简体拼音子类型 `617035939`，以 LANGUAGE_SWITCH 从原英文子类型 `1594443099` 切换；未安装输入法或工具链、重建 APK、新建 AVD，未改 UI 或固定 NSH。全程只用 L0 合成库与合成文本。

TalkBack 开启并绑定时，在首条用户名框触摸探索软键盘、抬起输入字母，候选同样触摸探索后抬起即提交。中文没有通过 `adb input text` 注入；公开合成主密码用 ASCII 注入，清空/重定位有 Ctrl+A、DEL、Tab 辅助。每个字母保存截图和 logcat，组字阶段中间不插导树；阶段边界导出 UIAutomator 树、输入法状态与日志。导树会暂时停启 TalkBack，恢复绑定后继续，因此不是纯读屏不中断的全流程。

### 输入、编辑与撤权结果

| 阶段 | 实际结果 / 证据前缀 |
| --- | --- |
| 拼音组字 | 修正首次坐标误触后，逐键 hecheng，字段预编辑为带下划线的 `he cheng`，候选“合成”；`correct-pinyin-*` / `correct-composing-hecheng` |
| 选词提交 | 选“合成”后字段为汉字“合成”，不再是预编辑拼音；`candidate-hecheng-focused` / `committed-hecheng` |
| 删除 | 一次软键盘删除后，实际整个“合成”清空并恢复 hint，**不是仅删除一个字通过**；`deleted-one` |
| 插入 | 从空字段逐键 hefa，预编辑 `he fa`，选“合法”后字段为“合法”；`insert-pinyin-*` / `composing-hefa` / `inserted-final` |
| 修改与读回 | 激活“修改”显示单字段已修改，清空 UI 到 hint，再激活“读取”精确返回“合法”；`modified` / `cleared-after-save` / `reread-result` |
| 普通锁库 | 授权已锁库、摘要消失、用户名恢复 hint；`locked` |
| 旧授权拒绝 | 另行重解锁后激活现有“锁库后旧句柄”探针，显示“旧句柄已拒绝”，摘要/字段清除；`reunlocked` / `revoked`。该状态只匹配 `STALE_SESSION`，见 [VaultPanel](../../tests/nsh_candidate/VaultPanel.tsx) |

本次覆盖组字、选词、整段删除后插入、字段读回与撤权；不宣称精确单字删除、中间位置插入、连续编辑流或整体 IME 验收通过。**K107 双停靠单列保留**：沿用 §11 复杂页 `field` 包装层名称站与内部 EditText 分离的已知观察，本轮没有重新统计停靠数，也未修复语义归属。

### 实际朗读、焦点与采集限制

`flow-final-logcat.txt.gz` 保留 SpeechController、TTS 调用/回调及无障碍焦点源；`speech-focus.json` 提取逐阶段朗读与 54 条 accessibility-focus 源记录，`summary.json` 另列 XML 的原生 `focused` 节点，不混淆两种焦点。组字中实际提示包括“合成.合作的何.成才的成”、hefa 输入到 hef 时的“合肥.合作的何.肥胖的肥”，选词提示为“合成”和“合法.合作的何.法律的法”。以上按日志原文记录，不修正其中汉字解释，不冒充中文听感质量。

四个组字/选词标记区间都有 `Speak call ... returned 0`；hecheng 组字候选提示有成功完成回调，但“合肥”提示紧接下一键 a 后回调 false，两次选词提示也未录得成功完成，不计完整播完。导树后的应用名、Editing 等重绑播报不补算选词完成，更不把 TalkBack on/off 当成组字朗读通过。录得部分真实朗读不等于全部提示完整、准确或听感合格。

失败与续测均保留：首轮缺少详细焦点日志，重启 TalkBack 进程加载临时日志偏好后继续；最初 c 坐标误触 x 的 `he xheng` 不算正确 hecheng 证据；驱动假定删除单字的断言失败后，从实际空字段继续插入；批量反向 Tab 未命中主密码后，按实际焦点重定位，再用触摸探索/激活完成重解锁与旧句柄探针。不把这些分段续测包装为一次顺畅连续通过；详情见外部 `NOTES.md` 及各 `*.log`。

### 证据与恢复

证据在 `~/k090-logs/k091-ime-talkback/`，含原始设置/输入法列表、原 TalkBack 偏好、驱动与恢复脚本、每阶段 PNG/XML/输入法转储、无损 gzip 的 logcat、`environment.json`、`speech-focus.json`、`summary.json`。`SHA256SUMS` 覆盖 186 个文件，自身 SHA-256 为 `69b2aeba8e5a7442cbad78efd8b8ff4a07aca3f4bbeaad0a795cd0058bebbff9`。

已目视复核 `correct-composing-hecheng.png`、`committed-hecheng.png`、`deleted-one.png`、`composing-hefa.png`、`reread-result.png`、`locked.png`、`revoked.png`、`restored-phone.png`：预编辑、候选、删除到空、合成汉字读回和锁库状态与记录一致，没有真实资料。

原 TalkBack XML 已写回并按字节核对；原默认输入法、选中子类型、完整启用子类型列表、辅助功能服务/启用值、字号均恢复，确认原 1080×2400 / 420dpi、font_scale=1.0、服务绑定/触摸探索及非 root adbd。恢复驱动的导入冲突、启用子类型顺序变化检查与重复 shell 转义错误均留有失败记录，最后按原字符串恢复并逐项断言通过，见 `restore-finalize-v2.log` / `restoration.log`。本轮尺寸密度未改；未删缓存、两个既有软链接或固定 debug/nsh。

未验其他字段/masked、多输入法、精确逐字编辑、纯读屏连续流程、中文语音质量、1k/10k 或大字体/多窗口组合、其他端、真机、另存/oracle、发行包与独立复核。K091 保持 DOING、K107 TODO；生产 writer、真实库写入和发行门禁不变。
