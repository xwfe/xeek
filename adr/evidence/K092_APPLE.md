# K092：macOS 与 iOS 模拟器的生命周期与宿主边界切片

日期：2026-11-22。**K092 仍为 TODO，K091 仍为 DOING。** 本文件只记录一台虚拟化 Mac（macOS 26.6.2，Apple M4 Pro 虚拟机，Xcode 26.6）和 iPhone 17 模拟器（iOS 26.5）上的实际结果：模拟器结果不是真机结果；所有应用包都是 ad hoc 签名（`Signature=adhoc`、`TeamIdentifier=not set`），不是发行签名，没有公证；没有独立安全复核。只用仓库内公开 L0 合成样本和合成口令。NSH 固定在 `v0.6.1`（`2f51d8611677c8a6bbad937b39756e8d0cc45350`），未修改上游。基线为 [K092_ANDROID](K092_ANDROID.md) 所在分支，环境同 [K091_APPLE](K091_APPLE.md)（Rust 1.100.0）。

“默认宿主”指 `nsh package` 生成的 release runner；“实验宿主”指本切片新增的 `tests/nsh_candidate/macos_host/` 与 `ios_host/`。两者装的是同一份界面包（`SecurityApp.tsx`）。实验宿主都不是生产宿主。

## 1. 本切片做了什么

- 共享 Rust 实验核心（`tests/nsh_candidate/rust/src/lib.rs`）新增 `host_revoke()`：进程级撤权代数，原生宿主可同步直调，不经 JS；`VaultSession::check` 发现代数变化即返回 `STALE_SESSION`。新增独立进程的集成测试 `rust/tests/host_revoke.rs`。
- `macos_host/`：Rust 写的 AppKit 实验宿主（只用 NSH 公开接口）、`build.py`（装包并 ad hoc 签名）、`probe.py`（经辅助功能接口解锁、触发一次真实系统事件、回前台读状态并点“保留票据”）。
- `ios_host/`：Rust 写的 UIKit 实验宿主和 `build.py`（模拟器包，ad hoc 签名）。
- 没有改 TSX、writer、样本、`nsh.json` 和 NSH 上游。

判读规则与 Android 相同：回前台后看状态是否为“已锁库”，再点“保留票据”。`STALE_SESSION` 表示旧票据被拒绝；`ERROR_AUTH` 是反例标记，表示旧票据仍读到了字段，即授权没有被撤销。

## 2. macOS：`NSH_APP_DIR`、更新、grants、feature

默认宿主（`nsh_macos_app::main`）读 `NSH_APP_DIR`（整个资源目录）和 `NSH_CHUNK_DIR`，不设 `policy.granted`（等于随包内声明），并调用 `nsh_engine::updates::launch`。实验宿主只从可执行文件自身位置取 `Contents/Resources/nsh`，不读环境变量和命令行参数，不调用 `updates::launch`，缺 `capabilities.json` 直接退出，并设 `bundle.policy.granted = Some(Capabilities::default())`。

覆盖探针沿用 K091 的外部资源目录（界面标题“NSH_APP_DIR 覆盖窗口”，声明 `clipboard: true`，按钮写系统剪贴板）。

| 检查（实际运行） | 默认宿主 | 实验宿主 |
| --- | --- | --- |
| 带 `NSH_APP_DIR`、`NSH_CHUNK_DIR` 启动 | 加载外部界面，窗口标题变成探针 | 仍是包内界面，窗口标题“keex 宿主实验” |
| 外部界面点“探测剪贴板授权” | “剪贴板写入放行”，`pbpaste` 得到探针文本 | 不适用（外部界面没有被加载） |
| 把包内资源换成声明 `clipboard: true` 的探针并重新 ad hoc 签名 | 未做（同一份探针经 `NSH_APP_DIR` 已放行） | 探针界面被加载，但点按钮得到“剪贴板拒绝 ERR_ACCESS_DENIED”，`pbpaste` 仍是事先放入的标记 |
| 二进制里的字符串 `NSH_APP_DIR` / `NSH_CHUNK_DIR` / `next.nshpkg` | 各 1 处 | 0 处 |
| 字符串 `tungstenite` / `NSURLSession` / `WKWebView` | 18 / 8 / 3 | 18 / 8 / 3 |

结论与限制：

1. 同样的环境变量覆盖对实验宿主失效；显式空 grants 在界面包声明了权限时仍然拒绝（上表第三行是运行反例，不是读代码）。
2. **包内资源被替换后重新 ad hoc 签名，实验宿主照样加载。** 宿主没有自己的资源完整性校验，只能依赖发行签名与公证，这一层是 BLOCKED。
3. **更新通路没有被运行验证。** 默认包内没有 `assets/nsh-updater.json`，`updates::launch` 在本实验包里不会改载；“下载的签名包替换随包界面”没有实测（没有签名根，也不应为此引入联网）。实验宿主不含这段代码的依据是没有调用它、且二进制里没有 `next.nshpkg` 字符串，这只是静态旁证。
4. **网络、WebSocket、WebView 的代码关不掉。** 实验宿主用 `default-features = false` 只开 `js`，但 `tokio-tungstenite` 是 `nsh-js` 的无条件依赖，URL 加载和 WebView 也没有公开 feature；两种宿主的字符串计数相同。能拒绝的只有空 capabilities 这一层；没有做抓包或系统级网络拦截来证明“不联网”。

## 3. macOS：系统事件是否撤权

`probe.py` 每个事件前重启应用并重新解锁、读取字段；事件期间核对了前台应用。锁屏和熄屏由人工触发（`prepare` → 操作 → `check`）。实验宿主的列是默认构建（原生通知里先直调 `host_revoke()`，再发 `keex.revoke`）。

| 系统事件 | 默认宿主 | 实验宿主 | 实验宿主收到的原生通知 |
| --- | --- | --- | --- |
| 最小化（⌘M） | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` | `NSWindowDidMiniaturize`、`NSWindowDidResignKey` |
| 切到访达 | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` | `NSApplicationDidResignActive`、`NSWindowDidResignKey` |
| 隐藏（⌘H） | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` | `NSWindowDidResignKey`、`NSApplicationDidHide`、`NSApplicationDidResignActive` |
| **调度中心（Mission Control）** | **“单字段已读取”，`ERROR_AUTH`** | **“单字段已读取”，`ERROR_AUTH`** | **没有任何通知** |
| **同应用另一窗口成为 key（“关于”面板）** | **“单字段已读取”，`ERROR_AUTH`** | 已锁库，`STALE_SESSION` | `NSWindowDidResignKey` |
| 锁屏（⌃⌘Q，输入系统密码解锁） | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` | `com.apple.screenIsLocked`、`NSApplicationDidResignActive`、`NSWindowDidResignKey` |
| 熄屏约 10 秒（`pmset displaysleepnow`，`caffeinate -u` 唤醒） | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` | `NSWorkspaceScreensDidSleep`、`com.apple.screenIsLocked` 等 |
| 系统睡眠与唤醒 | 未做（BLOCKED） | 未做（BLOCKED） | — |

发现：

1. **调度中心不撤权，实验宿主也补不上（失败项）。** 打开调度中心期间应用仍是前台、窗口仍算可见，NSH 的 `lifecycle()` 不变；实验宿主订阅的公开通知一条都没有到。库保持解锁，缩略图里的窗口内容可见（默认宿主）。
2. **默认宿主在同应用多窗口时不撤权。** 另一窗口成为 key 时应用仍是 active。实验宿主用 `NSWindowDidResignKeyNotification` 补上了；代价是任何系统面板、菜单附属窗口成为 key 都会锁库，是否可接受是产品决定。
3. 最小化、切换应用、隐藏、锁屏、熄屏在默认宿主上已经由 NSH `lifecycle()` 加 TSX 锁库覆盖。
4. 系统睡眠没有做：本机是虚拟机（`kern.hv_vmm_present=1`），`powerd` 持有 `PreventUserIdleSystemSleep`，`pmset sleepnow` 可能使远程会话无法唤回。`NSWorkspaceWillSleepNotification` 观察者和 NSH 的 `wakeCount` 路径都没有被真实睡眠验证。
5. 没有做：快速用户切换、屏保单独触发、全屏空间切换、台前调度、合盖、外接显示器。`NSWorkspaceActiveSpaceDidChange`、`NSWorkspaceSessionDidResignActive`、`com.apple.screensaver.didstart` 已订阅但没有被触发过。

### 撤权通路对照（`build.py` 第三个参数）

| 构建 | 调度中心 | 另一窗口成为 key |
| --- | --- | --- |
| `js`（只发 `keex.revoke`） | `ERROR_AUTH` | 已锁库，`STALE_SESSION` |
| `direct`（只直调 Rust） | `ERROR_AUTH` | **界面仍是“单字段已读取”**，保留票据 `STALE_SESSION` |
| `both`（默认） | `ERROR_AUTH` | 已锁库，`STALE_SESSION` |

`direct` 一行说明原生直调 Rust 的通路独立生效：JS 没有参与，旧票据已被拒绝。它同时暴露了这条通路的边界：

- 只拒绝授权。库的解密内存要等会话下一次 `lock` 才释放；界面上已经显示的内容不会消失，必须另有原生遮罩或界面通知。
- 撤权代数是进程级的，一次事件使进程内所有会话的票据失效，粒度粗。
- 这是放在实验 crate 里的最小实验，宿主是 Rust；契约要求的“Swift 直调 Rust、凭据扩展不依赖 NSH”没有实现，接口形态和 `VaultSession` 归属未定。
- **`keex.revoke` 经 JS 送达是已知限制**：JS 线程阻塞或界面未加载时不会执行。没有构造“JS 卡住”的运行场景（需要改共享 TSX），所以“JS 卡住时直调仍生效”只有上面 `direct` 构建和 Rust 集成测试两项间接证据。

## 4. macOS：截屏、录屏、系统剪贴板

实验宿主在每轮事件后把本应用所有窗口设为 `NSWindowSharingType::None`（窗口由 `run_app` 创建，宿主拿不到创建时机）。两个宿主都处于“单字段已读取”时：

| 检查 | 默认宿主 | 实验宿主 |
| --- | --- | --- |
| `CGWindowList` 的 `kCGWindowSharingState` | 1 | 0 |
| `screencapture -x` 全屏 | 窗口和标题摘要可见 | 图里没有这个窗口 |
| `screencapture -l <窗口号>` | 1200×832 窗口图 | `could not create image from window`，rc=1 |
| `screencapture -V 3` 录屏抽帧 | 窗口可见 | 帧里没有这个窗口 |
| 辅助功能接口读界面文本 | 可读 | **仍然可读**（`probe.py` 就靠它） |

限制：只测了系统自带 `screencapture` 和本会话的截图工具；没有逐项测第三方 ScreenCaptureKit 应用、隔空播放、远程桌面；物理拍屏不在防护范围；VoiceOver 字幕面板仍显示焦点控件名称。因为截图里看不到实验宿主窗口，实验宿主的界面证据是辅助功能文本和宿主日志。

系统剪贴板（先放入标记文本，再操作；两种宿主结果相同）：

| 操作 | 系统剪贴板 |
| --- | --- |
| 点“复制密码” | 不变（只进 Rust 私有 `MemoryClipboard`，应用内状态“剪贴板 owned”） |
| 在“首条用户名”输入框键入合成文本，⌘A、⌘C | **被写入**，类型是普通文本，没有 concealed 标记 |
| 随后锁库 | **仍在，不清除、不过期** |
| 在口令框（安全文本框）⌘A、⌘C | 不变 |

结论：空 grants 只拦 JS 的 `Clipboard` 接口，**拦不住原生文本框的编辑菜单复制**；可编辑的明文字段一旦显示，用户复制出去的内容不受锁库和到期控制（失败项，需要原生安全输入或自定义编辑菜单，本切片没有做）。这些运行里首条条目的用户名为空，所以没有测“读出的真实字段值被复制”。Rust 私有剪贴板的到期与所有权只在 headless 测试里验证，不能证明系统剪贴板行为。

## 5. iOS 模拟器

默认宿主（`nsh_ios_app::main`）只从可执行文件旁的 `nsh/` 取资源，不读 `NSH_APP_DIR`；调用 `updates::launch`；不设 `policy.granted`。iOS 的 `AppOptions` 只有 `trace`、`asset_base`、`support_dir`、`cache`、`fps`，**没有宿主通道**（`host` 只在嵌入式的 `SurfaceOptions` 上）。所以用 `run_app` 的实验宿主发不出 `keex.revoke`，这一项记为未实现；它做的是：空 grants、不调用 `updates::launch`、自有数据目录并标记不备份、失去活动状态时盖一层不透明视图、在 UIKit 通知里直调 `host_revoke()`。

操作方式：经模拟器辅助功能桥填入合成口令并点按钮；后台用 `simctl launch com.apple.Preferences`；切换器、锁屏、系统截屏用模拟器 Device 菜单；截图用 `simctl io screenshot`。

| 检查（模拟器） | 默认宿主 | 实验宿主 |
| --- | --- | --- |
| 进后台（切到“设置”）再回来 | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` |
| 进后台后的切换器卡片 | 显示“已锁库”的界面，无标题摘要 | 整张空白（遮罩） |
| 前台直接打开切换器时的卡片 | 显示“已锁库”的界面，无标题摘要 | 整张空白（遮罩） |
| 从切换器回来 | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` |
| 锁屏（模拟器无设备密码）再回来 | 已锁库，`STALE_SESSION` | 已锁库，`STALE_SESSION` |
| **系统截屏** | **截图里是已解锁的标题摘要**；回来后已锁库，`STALE_SESSION` | **截图里是已解锁的标题摘要**；回来后已锁库，`STALE_SESSION` |
| 包内资源换成声明 `clipboard: true` 的探针并重新 ad hoc 签名，点探针 | “剪贴板写入放行”，`simctl pbpaste` 得到探针文本 | “剪贴板拒绝 ERR_ACCESS_DENIED”，`simctl pbpaste` 仍是标记 |
| 运行后的数据容器 | 没有 `Application Support`（NSH 没写数据）；无备份相关标记 | 有 `Library/Application Support/keex`，带 `com.apple.metadata:com_apple_backup_excludeItem = com.apple.MobileBackup` |

实验宿主日志里的通知：进后台是 `UIApplicationWillResignActive`、`UIApplicationDidEnterBackground`；前台开切换器是 `UIApplicationWillResignActive`；系统截屏先 `UIApplicationUserDidTakeScreenshot` 后 `UIApplicationWillResignActive`；`UIApplicationProtectedDataWillBecomeUnavailable` 从未出现。

发现与限制：

1. **系统截屏拦不住（失败项）。** 通知在截图生成之后才到，iOS 没有公开接口禁止截屏；两种宿主都截到了已解锁内容，实验宿主只是事后撤权。录屏和镜像（`UIScreen.isCaptured`）没有实现也没有测。
2. 默认宿主的切换器卡片没有泄露内容，靠的是 JS 在系统拍快照前跑完锁库并清空界面；JS 卡住时这一点不成立。实验宿主的遮罩是原生的，不依赖 JS，但遮的是整窗。
3. **iOS 上直调通路没有被独立区分出来。** 所有测过的事件里 NSH `lifecycle()` 加 TSX 本身就会锁库，实验宿主的结果与默认宿主相同；能说明直调被执行的只有宿主日志、Rust 集成测试和 macOS 的 `direct` 构建。
4. grants 反例是运行结果。同一行也说明：**模拟器上包内资源被替换并重新 ad hoc 签名后，两种宿主都照样加载**；真机依赖代码签名，BLOCKED。iOS 默认包内同样没有 `nsh-updater.json`，更新通路没有被触发，也没有被验证为关闭。
5. 备份排除只验证到“目录带排除标记”。模拟器没有 iCloud 和电脑备份流程，是否真的不进备份没有验证；实验界面也没有往这个目录写数据。
6. 模拟器没有设备密码，数据保护级别（文件保护类）和 `ProtectedDataWillBecomeUnavailable` 路径没有验证。
7. “另存副本”在模拟器上写的是 Mac 的构建目录，真机没有这个路径；本切片没有改 `output_dir()`，也没有在实验宿主上跑另存。
8. 没有做：控制中心与通知中心下拉、来电、Siri、iPad 分屏与多窗口、进程被系统回收后的恢复、系统剪贴板（通用剪贴板、粘贴提示）、原生安全输入、VoiceOver 朗读。
9. 实验宿主启动时模拟器打印一条 `NSMapGet: map table argument is NULL` 和辅助功能包重复类的警告，默认宿主的探针包也有后者；未追查，不影响上表操作。

## 6. 自动测试

| 目标 | 结果 |
| --- | --- |
| `scripts/check.py` | rc=0（4 组基线检查通过） |
| Rust 单测（`--lib`，单线程） | 8/8 |
| Rust 集成测试 `host_revoke`（独立进程） | 1/1 |
| `nsh test`（headless，`--trace`） | 22/22（9 项 Rust，13 项 TSX） |
| `oracle_check.py` | 5/5 |
| `security_check.py --trace` | pass（私有哨兵缺席、TSX 负控制仍出现） |
| 秘密扫描 hook | 首次提交被阻断（764 项）：两个宿主 `Cargo.lock` 的公开校验和各 378 项、两个 `Cargo.toml` 的 NSH 固定提交 7 项、`probe.py` 一个变量名 1 项。校验和逐项核对后在 `tests/secret_scan/policy.json` 登记 4 条绑定路径与 SHA-256 的文本例外，变量改名；未使用 `--no-verify`，重跑通过后提交 |
| `nsh test --target macos`（AppKit 开发宿主） | **13 项中 4 项通过，9 项失败** |
| `nsh test --target ios` | 未做 |
| `tests/secret_scan/tests`（改了登记表后加跑） | 90 项中 86 项通过；失败的 4 项都是 `test_hook` 的重复安装/卸载用例，换回基线 `policy.json` 后同样失败，原因未查 |

`--target macos` 的 9 项失败都停在解锁：界面状态是 `SESSION_INACTIVE`，等不到“摘要已加载”或 `UNLOCK_FAILED`。K092 的界面在 `lifecycle()` 不是 active 时拒绝解锁，推测是开发宿主的测试窗口在本会话里不是前台应用；**原因没有确认**：用脚本循环把名字含 `nsh` 的进程切到前台后单独重跑 `Vault.test.tsx`，仍是 3 项中 2 项同样失败。通过的 4 项不需要解锁。**所以 K092 的生命周期、屏障、剪贴板用例在 macOS 开发宿主上没有验证，不是通过**；K091 时同一命令 6/6 通过是因为当时界面没有活动状态门。

headless 通过不代表原生行为；第 2–5 节的表格全部来自原生运行。实验宿主本身没有自动化测试，`probe.py` 是人工驱动的探针。

## 7. 阻塞与解除条件

| 阻塞 | 解除条件 |
| --- | --- |
| iOS 真机（后台、快照、锁屏、数据保护、备份、截屏录屏） | 可用的 iPhone/iPad、开发者账号、证书与描述文件 |
| 发行签名、公证、Gatekeeper 首次打开、资源完整性 | Developer ID 证书与公证凭据（本机 0 个签名身份） |
| macOS 系统睡眠与唤醒 | 实体 Mac，或能保证唤醒的虚拟机 |
| 读屏整页朗读（VoiceOver） | 可授予自动化权限的会话，或人工听读 |
| 签名更新包替换界面的实测 | 专用测试签名根与本地更新源；是否值得做由 K092 汇总决定 |
| 原生直调撤权的生产形态 | 决定 Swift 直调 Rust 的接口与 `VaultSession` 归属，并经独立审查 |
| 独立安全复核 | 人工独立审查者 |

## 8. 复现

```sh
export PATH=/opt/homebrew/opt/rustup/bin:$PATH RUSTUP_TOOLCHAIN=stable-aarch64-apple-darwin
export CARGO_TARGET_DIR="$HOME/nsh-k090/target" NSH="$HOME/nsh-k090/target/debug/nsh"
cd "$REPO/tests/nsh_candidate" && OUT="$PWD/macos_host/target/repro"

# macOS：默认包、实验宿主、逐事件探针（终端需要“辅助功能”权限）
"$NSH" package "$PWD/SecurityApp.tsx" --target macos --out "$OUT/macos-default"
env -u CARGO_TARGET_DIR python3.12 -B macos_host/build.py \
  "$OUT/macos-default/keex 合成实验.app" "$OUT/macos-host/keex 宿主实验.app" both
for event in minimize switch hide mission window clipboard; do
  python3.12 -B macos_host/probe.py "$OUT/macos-default/keex 合成实验.app" "$event"
  python3.12 -B macos_host/probe.py "$OUT/macos-host/keex 宿主实验.app" "$event"
done

# iOS 模拟器：默认包、实验宿主（需要已启动的模拟器）
"$NSH" package "$PWD/SecurityApp.tsx" --target ios-simulator --out "$OUT/ios-default"
env -u CARGO_TARGET_DIR python3.12 -B ios_host/build.py \
  "$OUT/ios-default/keex 合成实验.app" "$OUT/ios-host/keex 宿主实验.app"
xcrun simctl install booted "$OUT/ios-host/keex 宿主实验.app"
xcrun simctl launch --console-pty booted dev.keex.nshcandidate.host
```

日志、截图、应用包不入库；仓库保留第 2–7 节的逐项对照结果。例如 Mission Control 两种宿主均未撤权，另一窗口成为 key 时只有实验宿主撤权；这不是全部事件通过。复现入口为本节的 `tests/nsh_candidate/macos_host/build.py`、`probe.py` 和 `ios_host/build.py`，不依赖某台机器上的历史日志目录，也不将这些历史结果冒充本轮 Apple 复测。
