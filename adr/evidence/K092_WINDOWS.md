# K092：Windows 虚拟机上的默认宿主与实验宿主对照切片

日期：2026-11-22。**K092 仍为 TODO，K091 仍为 DOING。** 本文件只记录一台 Windows Server 2022 Standard 21H2（build 20348，cloud-hypervisor 虚拟机，8 vCPU，约 32 GB，虚拟显示 1600×1200，无声音设备）上的实际结果，不代表实体机、Windows 10/11 桌面版、其他显示或输入配置，也不代表其他平台。两个 exe 都**未签名**，不是发行包；没有独立安全复核。只用仓库内公开 L0 合成样本和合成口令。工具链同 [K091_WINDOWS](https://github.com/xwfe/xeek/pull/7)（Rust 1.100.0、MSVC 14.44、Windows SDK 22621、LLVM 18.1.8、Python 3.13.12）。NSH 固定为 `2f51d8611677c8a6bbad937b39756e8d0cc45350`，未修改上游。

## 1. 本切片做了什么

- 新增实验宿主 `tests/nsh_candidate/windows_host/`（不是生产宿主）：`src/main.rs`、`src/watch.rs`、`build.py`、`probe.ps1`、独立的 `Cargo.toml` 与 `Cargo.lock`。
- `tests/nsh_candidate/rust/src/lib.rs` 新增 `host_revoke()`：宿主原生线程不经 JS 直接让已发票据失效的最小实验，附一项单测。
- 默认宿主（`nsh package` 生成的 release runner）与实验宿主分别实测：`NSH_APP_DIR`、系统事件撤权、截屏录屏、系统剪贴板、K091 的两个界面问题。
- `tests/secret_scan/policy.json` 为新增的 `Cargo.toml`、`Cargo.lock` 各加一条例外（见第 8 节）。
- 没有改 `VaultPanel.tsx`、`nsh.json`、`host-grants.json`、核心、writer、样本。

## 2. 两个宿主

| 项 | 默认宿主 | 实验宿主 |
| --- | --- | --- |
| 来源 | `nsh package SecurityApp.tsx --target windows -o <目录>` | `windows_host/build.py` |
| 界面字节码 | exe 旁 `nsh\bundle.nshc`，`NSH_APP_DIR` 可改目录 | `include_bytes!` 编入 exe，运行时不读文件和环境变量 |
| `nsh_engine::updates::launch` | `main` 里调用 | 不调用 |
| capabilities | 取自所加载目录的 `capabilities.json` | `declared` 与 `granted` 都设为仓库 `host-grants.json`（空） |
| NSH feature | `nsh package` 日志：保留 `js`、`net`、`svg`，去掉 12 项（含 `websocket`、`updater`）；`webview`、`media` 日志未提及 | 只开 `js` |
| 窗口标题 | keex 合成实验 | keex 实验宿主 |
| exe | 46,484,992 字节，SHA-256 `cc2cb2cc…2ccf9` | 41,877,504 字节，SHA-256 `d4ed6b6b…6a7f`（无 trace） |
| 签名 | `NotSigned` | `NotSigned` |

实验宿主另有两个仅供实测的 feature：`trace`（把事件名写到 `%TEMP%\keex-k092-host-trace.log`，并接受一条测试消息）和 `native-only`（只直调 Rust 撤权，不发 `keex.revoke`）。实测用的 trace 构建 SHA-256 `a4facafe…e30c`，`trace,native-only` 构建 `571e3ae0…98a6`。第 4 节的最小化、Alt+Tab、多窗口和第 5、6 节的实验宿主结果是在加入 `host_revoke` 之前的 trace 构建（`2b70aa4c…3832`）上测的，之后没有重复；其余在最终构建上测。

**feature 没能关干净。** `cargo tree`（312 个 crate）里没有 `ureq`、`webview2-com`、`resvg`、`wgpu`、`naga`、`syntect`；但 `nsh-js` 无条件依赖 `tokio-tungstenite`、`rustls`、`tokio`，`nsh-engine` 无条件依赖 `nsh-updater`、`nsh-package`。这些代码仍链接进 exe，feature 只决定是否对 JS 暴露。只用公开接口、不改上游时去不掉。运行时没有检查实验宿主是否发起网络连接。

**锁文件不等于上游锁。** `windows_host/Cargo.lock` 取自 NSH 为本应用生成的 `.nsh/rust/Cargo.lock`，再由 cargo 裁剪到本 crate 的依赖，387 个 registry crate 里有 21 个版本比上游固定提交的 `Cargo.lock` 新（如 `rustls` 0.23.46 对 0.23.45、`rustls-webpki` 0.103.17 对 0.103.15、`webpki-roots` 1.0.12 对 1.0.9、`zip` 9.8.1 对 9.4.1）。默认宿主也是用这些版本构建的。没有对这些版本做许可证和维护情况复核。实验宿主没有新增 NSH 与 `serde_json` 之外的直接依赖。

## 3. `NSH_APP_DIR` 与更新替换

标记界面在仓库外重新构建（只显示一行标记文字并调用 `Clipboard.readText()`，`nsh.json` 省略 capabilities，`nsh build --release`）；系统剪贴板预置 21 个字符的合成文本。

| 手法 | 默认宿主 | 实验宿主（无 trace 构建） |
| --- | --- | --- |
| `NSH_APP_DIR` 指向标记目录 | **生效**：标题变为 `nsh`，显示标记文字，`剪贴板读取放行 length=21`（截图 14） | **失效**：标题和界面仍是 keex，状态“已锁库” |
| 把标记目录复制为 exe 旁的 `nsh\` | 这就是默认宿主的正常加载位置，未单独测 | **失效**：仍是 keex 界面 |
| 下载的签名包替换界面（`updates::launch`） | 代码路径存在；本包没有 `nsh\assets\nsh-updater.json`，**未在运行时触发，也没有验证为关闭** | 源码不调用；`nsh-updater` 仍被链接 |

K091 记录的风险在本次默认包上原样重现：同一个 exe 凭一个环境变量执行外部未签名字节码，授权也跟外部目录走。实验宿主对这两种手法失效。没有试过的手法：替换 exe 本身、DLL 劫持、调试器或注入、改写进程内存。

## 4. 系统事件是否撤权

方法：`probe.ps1 -Step setup` 经 UI Automation 用公开合成口令解锁并读取“登录 Login”的用户名（状态“单字段已读取”），做一次真实系统操作，再 `-Step check` 读状态文字并点“保留票据”。`STALE_SESSION` 表示旧票据被拒，`ERROR_AUTH` 是反例标记，表示旧票据仍能读。对照：不做任何事件直接 `check` 得到 `ERROR_AUTH`。

| 系统事件 | 实际操作 | 默认宿主 | 实验宿主 | 实验宿主 trace |
| --- | --- | --- | --- | --- |
| 锁屏 | `rundll32 user32.dll,LockWorkStation`（见下） | 锁屏期间已锁库，`STALE_SESSION` | 锁屏期间已锁库，`STALE_SESSION` | `session-lock` |
| 睡眠、休眠 | **BLOCKED** | 未测 | 未测 | — |
| 最小化 | 标题栏最小化，再还原 | 已锁库，`STALE_SESSION`（截图 02、03） | 已锁库，`STALE_SESSION` | `minimize`、`foreground-lost` |
| Alt+Tab 到其他应用 | 真实按键，切到 Docker Desktop 再切回 | 已锁库，`STALE_SESSION`（截图 04） | 已锁库，`STALE_SESSION` | `foreground-lost` |
| 控制台会话断开再接回 | SYSTEM 计划任务执行 `tsdiscon 1`，约 12 秒后 `tscon 1 /dest:console` | 断开期间已锁库，`STALE_SESSION` | 断开期间已锁库，`STALE_SESSION` | `session-disconnect`、`session-lock`、`session-connect`、`session-unlock` |
| 远程桌面客户端断开重连 | **BLOCKED** | 未测 | 未测 | — |
| 多窗口 | 同一宿主开两个实例，解锁 A 后点 B，再点回 A | A 已锁库，`STALE_SESSION`（截图 05） | A 已锁库，`STALE_SESSION` | `foreground-lost` |

说明：

1. **在这台虚拟机上，默认宿主在测到的五类事件里都撤权了**，没有发现默认宿主不撤权、需要实验宿主补位的事件。这与 Android 最近任务的结果不同。所以上表不能证明实验宿主的系统通知在这些事件上有额外作用：实验宿主同时带着 NSH 的 `lifecycle()`，两条路无法从结果上区分。
2. **`keex.revoke` 单独生效**（trace 构建）：窗口留在前台、不发生任何系统事件，`probe.ps1 -Step revoke` 向监视窗口投递测试消息，trace 记 `test-message`，界面变为“已锁库”，保留票据 `STALE_SESSION`。这条路经 JS 送达，JS 不执行时不生效，**不是生产撤权路径**。
3. **原生直调 Rust 撤权的最小实验**（`trace,native-only` 构建，不发 `keex.revoke`）：同样投递测试消息后，界面仍显示“单字段已读取”，用户名框里的 14 个字符仍在，但保留票据返回 `STALE_SESSION`，重新解锁正常。即 `host_revoke()` 不经 JS 就让旧票据失效；它不清界面已显示的内容，已解密的库要到下一次操作校验失败或 JS 调 `lock` 时才丢弃，另存副本中途的写文件步骤不看这个计数。正常构建先调 `host_revoke()` 再发 `keex.revoke`。
4. 锁屏：计算机控制工具注入的 Win+L 不触发锁屏（安全热键），改用 `LockWorkStation`。锁屏后 `OpenInputDesktop` 返回拒绝访问，屏幕截取失败。**没有用口令解锁**（本机账号口令未知）：锁屏期间经 UI Automation 读状态并点“保留票据”，再用上面的 SYSTEM 断开再接回回到桌面。所以“锁屏后人工输入口令解锁再看界面”没有做。
5. 控制台断开再接回是本机控制台会话的 `tsdiscon`/`tscon`，不是远程桌面客户端的断线重连。
6. 实验宿主在切回途中任务切换窗口取得前台时也会记一次 `foreground-lost`，属多撤一次。
7. 电源挂起和恢复的处理代码没有被任何真实事件执行过。

## 5. 截屏与录屏

实验宿主对本进程的顶层窗口调用 `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`。`GetWindowDisplayAffinity`：默认宿主 `0x0`，实验宿主 `0x11`（两个实例、无 trace 构建都是）。两个宿主都在前台解锁并显示合成用户名时取证：

| 取证方式 | 默认宿主 | 实验宿主 |
| --- | --- | --- |
| GDI `CopyFromScreen` 全屏 | 条目标题和 `synthetic-user` 可见 | 窗口不出现，露出它后面的窗口 |
| `PrintWindow(PW_RENDERFULLCONTENT)` | 正常界面（采样 49 种颜色） | 返回成功但全黑（1 种颜色） |
| ffmpeg 9.0.2 `gdigrab` 录屏 3 秒 | 内容可见 | 窗口不出现 |
| Alt+PrtSc 到剪贴板 | 未测 | 得到的是窗口后面的内容 |
| 会话自带的屏幕截取 | 可见 | 窗口不出现（截图 01、06） |
| ffmpeg `ddagrab`（桌面复制 API） | **未测到** | **未测到** |

限制：

- `ddagrab` 报 `Failed to create D3D11VA device`（rc=171），桌面复制和 Windows.Graphics.Capture 这类路径在本机没有测到。
- 没有实体显示器、相机或采集卡，无法独立确认人眼所见与外接采集。
- **UI Automation 不受影响**：窗口排除出捕获后，同会话进程仍能读到用户名框的值和全部控件文字，本切片的探针就是这样工作的。排除捕获不是对同会话进程的隔离。
- 因为截不到，实验宿主窗口的外观只能经 UI Automation 间接确认，没有任何它的界面截图。
- `WDA_EXCLUDEFROMCAPTURE` 需要 Windows 10 2004 以上；更旧系统上的行为没有测。

## 6. 系统剪贴板

实验页的“复制密码”进的是 Rust 私有内存剪贴板，不是系统剪贴板；下表把两者分开。系统剪贴板序号、所有者和格式用 `GetClipboardSequenceNumber`、`GetClipboardOwner` 和格式枚举读取。

| 操作 | 默认宿主 | 实验宿主 |
| --- | --- | --- |
| 点“复制密码” | 系统剪贴板不变（界面状态未记录） | 界面“剪贴板 owned”，审计 `COPY_1`；系统剪贴板不变 |
| 在用户名框里真实 Ctrl+A、Ctrl+C | 系统剪贴板得到明文 `synthetic-user`，所有者是该进程 | 同左 |
| 该次复制带的格式 | `DataObject`、`CF_TEXT`、`CF_UNICODETEXT`、`EnterpriseDataProtectionId`、`Ole Private Data`、`CF_LOCALE`、`CF_OEMTEXT` | 同左 |
| 在口令框（掩码）里 Ctrl+A、Ctrl+C | 系统剪贴板不变（截图 10） | 未测 |
| 锁库之后 | 未测 | 系统剪贴板里的 `synthetic-user` 仍在 |

结论：

- **没有任何排除格式。** NSH 的 `Input` 复制时不带 `ExcludeClipboardContentFromMonitorProcessing`、`CanIncludeInClipboardHistory`、`CanUploadToCloudClipboard`。在开启了历史或云同步的系统上，这样复制出来的字段按系统默认处理。两个宿主一样，实验宿主没有改善。
- **锁库不清系统剪贴板。** 私有剪贴板的到期和所有权规则管不到用户从输入框里复制走的内容。
- 没有做“界面主动把秘密写入系统剪贴板”的路径：空 capabilities 下 `Clipboard` 不可用，实验页也不走它。
- **剪贴板历史与云同步：BLOCKED。** 本机 `Clipboard.IsHistoryEnabled()` 与 `IsRoamingEnabled()` 都是 False，`GetHistoryItemsAsync` 返回 `ClipboardHistoryDisabled`，Win+V 不出面板，Server 2022 的设置里没有剪贴板页（截图 07）；临时写入 `EnableClipboardHistory=1` 无效，已删除。历史里是否留存、是否上云没有测到。

## 7. K091 的两个界面问题

只能在默认宿主上目视（实验宿主截不到），界面是同一份 TSX。

| 问题 | K091 | 本次 |
| --- | --- | --- |
| 英文键盘布局下注入的中文在输入框里显示为方框 | 存在 | **仍然存在**：向搜索框注入“登录 合成集中关联账户”，UI Automation 读到的值正确，画面是方框（截图 11）。列表和标签里的中文正常 |
| 键盘焦点没有可见指示 | 存在 | **部分解决**：输入框有绿色边框（截图 08、10），浅色按钮有绿色焦点环（截图 12）；深绿色主按钮“解锁”“修改”取得焦点时看不出变化（截图 13，UI Automation 确认焦点在“修改”上） |

另外：三个输入框现在有可访问名称（口令、搜索标题、用户名），K091 记录的无名称问题不再出现。微软拼音组字输入本次没有重测。

## 8. 自动检查

| 检查 | 结果 |
| --- | --- |
| Rust 单测（debug，`--test-threads=1`） | 9/9（新增 `host_revoke_rejects_issued_tickets_without_lock_call`） |
| `nsh test`（Windows 上的 headless，含 `--trace`） | 22/22，rc=0，3 分 3 秒 |
| `oracle_check.py` | 5/5 |
| `security_check.py --trace` | pass（私有哨兵缺席，TSX 负控制出现） |
| `scripts/check.py`（LF 工作树，`PYTHONTZPATH`） | 4 组通过，rc=0 |
| 秘密扫描（WSL Ubuntu，原生 Windows 的 hook 返回 `UNSUPPORTED_PLATFORM`） | 工作树扫描 414 个文件 0 发现；暂存区扫描由提交钩子运行。首次工作树扫描 391 项命中，处理见下 |
| 实验宿主构建 | 无 feature、`trace`、`trace,native-only` 三种都通过；首次完整构建 3 分钟 |

实验宿主没有自动测试；第 3 到 6 节全部是手工驱动加探针脚本的结果。

首次工作树扫描的 391 项命中都来自本切片新增文件，没有绕过扫描：

- `windows_host/Cargo.lock` 的 387 个 registry 校验和、`windows_host/Cargo.toml` 的 3 处 NSH 完整 Git rev：按 `rust/Cargo.lock` 的先例在 `tests/secret_scan/policy.json` 各加一条按文件 SHA-256 固定的 `HexHighEntropyString` 例外。校验和核对：374 项与本机 cargo 缓存的 crate 归档逐一 SHA-256 一致；13 项是未下载的非 Windows 目标 crate，其中 12 项与上游固定提交的 `Cargo.lock` 或已入库锁文件一致，`nix 0.32.0` 与 crates.io 索引一致。**这是对扫描策略的改动，需要审查者确认。**
- `probe.ps1` 的 1 项 `KeywordDetector`：合成口令原先是名为 `Password` 的参数默认值，改为在填值处直接写公开合成口令，没有加例外。

最终工作树重建的 trace 构建（SHA-256 `7bab28e0…7e85`，与前面实测用的 `a4facafe…e30c` 不同，构建不可逐字节复现）只重跑了无事件对照（`ERROR_AUTH`）和测试消息撤权（`STALE_SESSION`）。

## 9. 限制与未验证

- `keex.revoke` 经 JS 送达；JS 阻塞或界面未加载时不执行。`host_revoke()` 是进程内全局计数，只证明“不经 JS 可以让票据失效”，没有清内存、清界面，也没有解决 `VaultSession` 归属；不是生产接口，未经独立审查。
- 监视线程用 10 毫秒定时器轮询，给新窗口补排除捕获；窗口创建到首次设置之间有间隙，没有测这段间隙里能否被截到。
- 实验宿主用 `unsafe Bundle::bytecode` 加载编入的字节码；可信前提是构建链，没有签名校验。
- 实验宿主没有走另存副本、一千条和一万条样本；`VaultSession` 的输出目录仍是构建机上的仓库路径。
- 口令仍经 TSX `Input`，[K092](K092.md) 记录的原始 trace 明文风险不变。
- 没有测事件到撤权的延迟。
- 未验证：实体机、Windows 10/11、高 DPI、多显示器、触摸、实体 GPU、快速用户切换、UAC 安全桌面、屏幕保护、讲述人整页朗读、其他输入法。

## 10. 阻塞与解除条件

| 阻塞 | 原因 | 解除条件 |
| --- | --- | --- |
| 睡眠、休眠唤醒 | `powercfg /a`：固件与虚拟机监控程序不支持 S1–S3 和休眠 | 实体机，或提供 S3/S4 的虚拟机 |
| 远程桌面客户端断开重连 | 本机账号口令未知，没有可用的 RDP 客户端环境 | 专用测试账号口令和一台可连入的客户端 |
| 锁屏后用口令解锁 | 同上 | 专用测试账号口令 |
| 剪贴板历史与云同步 | Server 2022 上历史不可用 | 开启历史的 Windows 10/11；云同步另需专用合成测试微软账号 |
| 桌面复制类录屏、外接采集 | 无 D3D11 设备，无实体显示 | 带 GPU 的实体机，外加相机或采集卡 |
| 发行签名、安装包 | 没有证书；未装 Inno Setup | 专用测试证书或签名服务及流程授权 |
| 更新替换路径的运行时验证 | 需要更新配置、签名密钥和包 | 专用测试密钥与一个本地更新源 |
| 原生撤权的正式形态 | 涉及 `VaultSession` 归属与跨平台接口 | 接口决定并经独立审查 |
| 独立安全复核 | — | 人工独立审查者 |

## 11. 复现

Git Bash，工具链环境变量同 K091 Windows 切片：

```sh
NSH="$HOME/nsh-k090/target/debug/nsh.exe"
OUT="$REPO/tests/nsh_candidate/windows_host/target/repro"
"$NSH" package "$REPO/tests/nsh_candidate/SecurityApp.tsx" --target windows -o "$OUT/default-pkg"
python -X utf8 "$REPO/tests/nsh_candidate/windows_host/build.py" "$NSH" "$OUT/host-out" --features trace
PROBE="$REPO/tests/nsh_candidate/windows_host/probe.ps1"
probe() { powershell -NoProfile -ExecutionPolicy Bypass -File "$PROBE" "$@"; }
probe -ProcessId <pid> -Step setup -Search Login   # 窗口须在前台
# 做一次系统事件，回到前台
probe -ProcessId <pid> -Step check
probe -ProcessId <pid> -Step revoke                # 仅 trace 构建
NSH_APP_DIR='<标记目录>' <exe>                      # 覆盖对照
```

会话断开再接回：以 SYSTEM 身份的一次性计划任务执行 `tsdiscon 1`，等待后 `tscon 1 /dest:console`，测完删除任务。截屏用 `System.Drawing` 的 `CopyFromScreen` 与 `PrintWindow`，录屏用 `ffmpeg -f gdigrab`，剪贴板用 Win32 剪贴板函数和 `Windows.ApplicationModel.DataTransfer.Clipboard`。

## 12. 截图

截图不入库（没有为它扩大秘密扫描的二进制白名单），内容只有公开合成数据；以下保留逐图摘要与 SHA-256，而不依赖某台机器的存储目录。结论见第 2–10 节的默认/实验宿主对照表，复现使用第 11 节的仓库脚本；不将历史截图冒充本轮复测。

| 文件 | SHA-256 |
| --- | --- |
| `01-host-appdir-ignored-and-absent-from-capture.png` | `4b221e8c648225e315f3294a2777dd8e194ee9bbc64c110a167361b51fea2723` |
| `02-default-unlocked-read.png` | `579e3d1d14ce5ff3bf5134fc9e890c6b3db9bc81df813baf4dc1d3ff16eefd7b` |
| `03-default-after-minimize-locked.png` | `a2cfff6c69db4da21f038f9fa86b4a7aad332aa49de417c4f5a3f43147aa1698` |
| `04-default-alt-tab-inactive-locked.png` | `67f971c720d6c44a2a4382f3771189799b6379afde9c9fa8e877f534c29de300` |
| `05-default-two-windows-inactive-one-locked.png` | `4c45d5290ccb9fc31c63a2a0a4d3ef0eb8ade272f7bc514e60d4aeac323756e6` |
| `06-two-host-windows-both-absent-from-capture.png` | `3033a12c732894998921a2312d8c1ba4380d6dcb0dfd04c7baa6ce3cb8ab66d3` |
| `07-server2022-no-clipboard-settings-page.png` | `f0b02f5a40921bbc605b1045a3384f4d89082d1e11ea332eb51f4c89f89bbc79` |
| `08-default-field-selected-focus-ring.png` | `1b01c597862b4c19d9614572675b6fe360bdf956eae17f2e131695bfcc6931de` |
| `09-default-unlocked-login-field-read.png` | `7729dc1bcc863b945b8d780738751d7a8a0deee10ea38a8e442cd18988e4ae39` |
| `10-default-password-field-masked-selected.png` | `ba83584e12d3024b353580fe9f8dab0a0150bb69a51fd9a5760a53f58a1cbf55` |
| `11-default-injected-chinese-tofu.png` | `d3bfb6eec3dbf764d0593ae89b2a7469429bf3ff2a427e8e93e2dfc776a1a68f` |
| `12-default-tab-focus-ring-visible.png` | `b84de36191767d7d8d9683e44bea0a0c2b59c5953f601ab94c97dcaf720d35d7` |
| `13-default-focus-on-primary-button-no-distinct-ring.png` | `ac88a8ca9c69ac8f32e3db519075ec46e62b26e6e0c46f3877272a5f59715134` |
| `14-default-appdir-override-marker-clipboard-allowed.png` | `bc1181ccb6793c1dfbd1933b637e78f79559c3be0042f764a103b9bbf8207186` |
| `c-hostfg-gdi-screen.png` | `072a7d0a7883e1881d8434a81297e55a0fa41d95fbd9e866d55554b888a84f3a` |
| `c-hostfg-printwindow-host.png` | `66e31285155863faef10985b4de5c069897ab1558c6bbbfb03549c0ddaca6b8e` |
| `c-hostfg-rec-gdigrab-lastframe.png` | `6fe135d8def8a2171e3f97eaf4f3ffc48a1c3ad5fa1ce0c5f3ef1caf618098a9` |
| `c-hostfg-altprtsc-clipboard.png` | `59614789283f5dd04a752bf15d6c4bb0098c2a3bc7cf4d33641ae2a5f1dd2eb2` |
| `c-defaultfg-gdi-screen.png` | `3653ebb3e0cfcbc2af4540b27937fef6371ac0a1d2ec6c0aa16f699093b3aa6a` |
| `c-defaultfg-printwindow-default.png` | `ab1f8b87523e5d631868403fdb4edc9ab6a0936178371328f313bae948f765fc` |
| `c-defaultfg-rec-gdigrab-lastframe.png` | `6df4d653d7827847ad4cdaba19b809c2f4036d17c88f3e9c3cc667b337a61f60` |
