## K091 Windows 切片复现

只验证 Windows Server 2022 虚拟机上的未签名 Win32 宿主，不计真机、签名包或其他平台通过；实际结果、缺口与 BLOCKED 项见 [K091_WINDOWS](../../adr/evidence/K091_WINDOWS.md)。

前置：Rust 1.100.0（`x86_64-pc-windows-msvc`）、VS Build Tools 2022 的 C++ 工具与 Windows SDK、LLVM/libclang、Python 3.12+、Git for Windows（以下命令在 Git Bash 中执行）。工作树须为 LF（Git for Windows 默认会转 CRLF，使设计稿摘要核对失败）；Windows 没有系统 IANA 时区库，需解压 PyPI 的 tzdata 并用 `PYTHONTZPATH` 指向其 `zoneinfo`。

```sh
export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-msvc
export LIBCLANG_PATH="<libclang.dll 所在目录>" PYTHONTZPATH="<tzdata 解压目录>/tzdata/zoneinfo"
git -C "$HOME/nsh-k090" rev-parse HEAD   # 必须为 2f51d8611677c8a6bbad937b39756e8d0cc45350
(cd "$HOME/nsh-k090" && cargo build --locked -p nsh-cli)
cargo fetch --locked --manifest-path tests/reference_writer/Cargo.toml
python -m pip --isolated --disable-pip-version-check install --only-binary=:all: \
  --target tests/kdbx_oracle/.deps-argon2 -r tests/kdbx_oracle/requirements.txt
PYTHONPATH=tests/kdbx_oracle/.deps-argon2 python -B -c \
  'import importlib.util; s=importlib.util.spec_from_file_location("build", "tests/wasm_core/build.py"); m=importlib.util.module_from_spec(s); s.loader.exec_module(m); print(m.patched_source())'
cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --lib -- --nocapture --test-threads=1
export CARGO_TARGET_DIR="$HOME/nsh-k090/target"
"$HOME/nsh-k090/target/debug/nsh.exe" test "$PWD/tests/nsh_candidate" --trace
python -B tests/nsh_candidate/oracle_check.py
python -X utf8 -B scripts/check.py
```

`RUSTUP_TOOLCHAIN` 用来避免 NSH 的 `rust-toolchain.toml` 拉取滚动 stable 和交叉 target。

Win32 宿主（均未签名）：

```sh
# 开发宿主（debug，带开发服务器）
"$HOME/nsh-k090/target/debug/nsh.exe" run "$PWD/tests/nsh_candidate"
# release runner；输出目录放在仓库外。没有 Inno Setup 时只生成目录与 zip，不生成安装包
"$HOME/nsh-k090/target/debug/nsh.exe" package "$PWD/tests/nsh_candidate" --target windows -o "$HOME/k091-win/pkg"
```

启动后按 Vault.test.tsx 的同一流程手动操作：选样本 → 输入公开合成口令 → 解锁 → 翻页/搜索 → 读取首条用户名 → 修改单字段 → 再次输入口令后保存新副本 → 锁库并验证旧句柄。宿主写出的副本与 receipt 落在 `rust/target/outputs`（release runner 也写回构建机的这个路径），随后再跑一次 `oracle_check.py` 即对照 Win32 副本。

`windows/` 下三份 PowerShell 脚本经 UI Automation 观察已启动的宿主，只使用公开合成口令：

```powershell
powershell -NoProfile -File tests\nsh_candidate\windows\uia_edits.ps1 -ProcessId <pid>
powershell -NoProfile -File tests\nsh_candidate\windows\uia_tab_order.ps1 -Steps 30      # 需宿主窗口在前台
powershell -NoProfile -File tests\nsh_candidate\windows\uia_unlock_timing.ps1 -ProcessId <pid> -Label release-runner
```

计时脚本的结果含 UIA 调用与 20 ms 轮询开销，只作观测。秘密扫描 hook 不支持原生 Windows；本切片在 WSL（Linux x86_64 / CPython 3.12）中安装并从 WSL 的 git 提交，扫描命令需带 `-S`。

# NSH 固定候选与 K091 Linux-headless 切片（仅 L0）

证据和限制见 [K090](../../adr/evidence/K090.md)、[K091](../../adr/evidence/K091.md)。本目录不是生产客户端。五导航的密码页现通过 `keex/vault` Rust class 调用原有 `tests/wasm_core`，只打开编译时固定的公开 L0 样本，不提供任意文件入口，不另写 writer/加密。手机底部五导航，宽屏同序侧栏；尚未视觉验证。

本地列表每次发起分页或标题搜索时，同时清空旧摘要和首条用户名编辑目标/草稿；请求被拒绝时不保留失去编辑目标的旧列表。只有成功返回有效的新页后才重新绑定首条。

## K091 当前切片复现

仅验证 Linux-headless，不计 Android/iOS/macOS/Windows 任一端通过。使用 K090 固定版本 CLI、Rust/Cargo 1.100.0 和 Python 3.12；`rust/Cargo.toml` 的 nsh-core 使用公开 Git URL 和完整 rev 固定到下方 commit，Cargo 自行管理 checkout，不依赖本机绝对路径。CLI 必须同为该固定提交的 0.6.1；其 Rust app 生成器识别 Git 锁定 checkout，统一生成宿主与 app 的 NSH 来源，避免重复 nsh-core 类型。没有 GTK、NSH 源码或二进制入库。

从 xeek 根串行运行（首次 Cargo 下载需联网）：

```sh
git -C "$HOME/nsh-k090" rev-parse HEAD
# 必须为 2f51d8611677c8a6bbad937b39756e8d0cc45350，且源码工作树干净。
cargo fetch --locked --manifest-path tests/reference_writer/Cargo.toml
# oracle 依赖只装项目缓存；版本登记在 K091 证据，不用 macOS wheel 哈希冒充 Linux。
python3.12 -m pip --isolated --disable-pip-version-check install --only-binary=:all: \
  --target tests/kdbx_oracle/.deps-argon2 -r tests/kdbx_oracle/requirements.txt
PYTHONPATH=tests/kdbx_oracle/.deps-argon2 python3.12 -B -c \
  'import importlib.util; s=importlib.util.spec_from_file_location("build", "tests/wasm_core/build.py"); m=importlib.util.module_from_spec(s); s.loader.exec_module(m); print(m.patched_source())'
cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --lib -- --nocapture --test-threads=1
export CARGO_TARGET_DIR="$HOME/nsh-k090/target"
"$HOME/nsh-k090/target/debug/nsh" test "$PWD/tests/nsh_candidate/Vault.test.tsx"
"$HOME/nsh-k090/target/debug/nsh" test "$PWD/tests/nsh_candidate/App.test.tsx"
"$HOME/nsh-k090/target/debug/nsh" test "$PWD/tests/nsh_candidate/Denied.test.tsx"
python3.12 -B tests/nsh_candidate/oracle_check.py
```

`patched_source()` 复用原构建入口：先核对 keepass 0.15.3 缓存归档哈希，再应用原 K003 八份补丁，输出到已忽略的 wasm_core/target/source。无需执行含 Darwin 工具链路径的整个 build.py，也不复制 core.rs。新 crate 的 Cargo.lock 固定本切片依赖；不能用它替换原 wasm_core/Cargo.lock。

`Vault.test.tsx` 驱动打开/解锁、分页和无命中搜索、单字段读取/编辑、保存新副本、锁库旧句柄拒绝、错误密码和立即取消。新副本只写 `rust/target/outputs/copy-*.kdbx`，使用 create_new；`receipt-<sample>.json` 分别指向三份固定样本的最近输出供 oracle 核对。测试不覆盖样本、不把副本入库。oracle 按登记 SHA 核对源样本，严格比较预期编辑和新增历史之外的所有语义，并以无编辑/无关修改/目标缺失作为负控制。

规模桥接增加 `Scale.test.tsx`：单独运行该文件，或用上面的同一环境运行 `nsh test "$PWD/tests/nsh_candidate" --trace`，再运行 oracle。目录命令同时执行 Rust 测试。只选择 baseline、scale-1000、scale-10000 三份编译时固定 L0 输入，切换撤销旧票据。page 返回 `{rows, coreMs}`，不返回整库。计时及边界见 K091 最新增量；render_visible 含测试驱动等待，不能当纯渲染耗时或帧率。

类型由 Rust `#[class]` / `JsObject` 生成在 `.nsh/types/keex/vault.d.ts`，不手写另一份运行时桥；列表只有 `{id,title}`、上限 50，字段单独读取，修改只开放 UserName。TSX 信号不保存整库 JSON/长期密钥，也不使用 Storage。合成口令仍经过 JS Input；masked 不构成安全输入或可擦除保证。

锁库提升 Rust epoch 并清掉当前会话；后台操作独占 Vault，结果交付再核对 binding/epoch；JS 也以 uiEpoch 丢弃已锁库的界面更新。取消是撤销交付，不是中断 KDF。已进入系统写入的密文副本可能仍落盘；不承诺原子保存取消、多进程/多窗口或进程终止恢复。详见 K091 未运行项。

导入 nsh/base 的 Input 会触发 `statusBar` 拒绝告警；已定位为显式 `{}` 生效，不是环境变量/SDK 缺失。不为消除告警扩大能力。模块里的 Rust 代码本身是受信任宿主代码，**不因空 capabilities 自动受文件沙箱约束**，故固定输入与输出目录都在 Rust 限定。

## K091 macOS / iOS 模拟器切片复现

证据、限制与 BLOCKED 见 [K091_APPLE](../../adr/evidence/K091_APPLE.md)。只算 macOS 桌面（ad hoc 包）与 iOS 模拟器；不算 iOS 真机、iPad 或其他端。需要 macOS、Xcode（含 iOS 模拟器运行时）、rustup stable、Python 3.12；不需要开发者账号。先完成上一节到 `cargo test` 为止的准备步骤，再从 xeek 根运行：

```sh
export PATH=/opt/homebrew/opt/rustup/bin:$PATH RUSTUP_TOOLCHAIN=stable-aarch64-apple-darwin
export CARGO_TARGET_DIR="$HOME/nsh-k090/target"
NSH="$HOME/nsh-k090/target/debug/nsh"   # 在 $HOME/nsh-k090 内 cargo build --locked -p nsh-cli；须为 nsh 0.6.1 (2f51d86)

# macOS AppKit 开发宿主跑 TSX 用例，再核对副本；--foreground 让窗口 active，
# 否则 K092 生命周期会按后台窗口锁库，解锁用例全部超时。
"$NSH" test "$PWD/tests/nsh_candidate" --target macos --foreground
python3.12 -B tests/nsh_candidate/oracle_check.py -v

# iOS 模拟器开发宿主（先启动一个模拟器）
xcrun simctl boot <模拟器 UDID>; open -a Simulator   # xcrun simctl list devices 查 UDID
"$NSH" test "$PWD/tests/nsh_candidate" --target ios
python3.12 -B tests/nsh_candidate/oracle_check.py -v

# 打包后人工走流程（release runner，ad hoc 签名）
"$NSH" package "$PWD/tests/nsh_candidate" --target macos --out "$HOME/k091-apple-out/macos"
open "$HOME/k091-apple-out/macos/keex 合成实验.app"
"$NSH" package "$PWD/tests/nsh_candidate" --target ios-simulator --out "$HOME/k091-apple-out/ios-sim" --run
```

注意：

- 在 `$HOME/nsh-k090` 内运行任何 `rustup`/`cargo` 前先设置 `RUSTUP_TOOLCHAIN`。上游 `rust-toolchain.toml` 是滚动 `stable` 加 iOS/Android 目标，不设置会让 rustup 自动升级全局 stable 并安装这些目标；iOS 构建确实需要 `aarch64-apple-ios-sim`，安装前应先得到确认。
- iOS 首次构建会在 `$HOME/nsh-k090/target` 新增大量产物；本次曾因磁盘写满报 `No space left on device`，清理该目录的中间产物后通过。
- `--target ios` 不接受 `open` 的 `width`/`height`/`platform`；`open.ts` 的 `openApp` 退回设备全屏并记 `NSH_FALLBACK`，`openSized` 在目标支持时运行布局/平台用例，否则记 `NSH_SKIP` 并 return。K092 生命周期注入 `setLifecycle`/`wake` 仅 headless，原生目标复用同一 `unsupported()` 并记 `NSH_SKIP`；宿主撤权事件仍由原生通知覆盖。这些标记只用于核对实跑/跳过计数，运行器仍把提前 return 计为 passed，证据按标记折算。
- 搜索框与字段编辑框关闭了 `autoCapitalize`/`autoCorrect`：iOS 默认会把 `synthetic-nsh-edit` 改写成别的词，oracle 会以 `edit missing` 失败。
- 口令见 `tests/fixtures/kdbx` 的 manifest（公开合成值）：基础 `keex-synthetic-V41-VAULT`，规模样本 `keex-synthetic-M41-SCALE-<1000|10000>-SMALL`。人工流程每做完一个样本的“保存新副本”都会更新对应 receipt，三份都保存后再跑 oracle；重跑前删除 `rust/target/outputs`。
- 模拟器与 Mac 共用文件系统，所以模拟器里的“另存新副本”直接写进本仓库的 `rust/target/outputs`。真机没有这个路径，不能据此认为真机可保存。
- `NSH_APP_DIR` 指向外部资源目录时，打包出的 macOS runner 会加载该目录的界面与 capabilities 而不是包内资源（已实测生效）；不要把这个包当作已封闭的发行宿主。

## K091 Android 模拟器切片复现

证据与限制见 [K091_ANDROID](../../adr/evidence/K091_ANDROID.md)。只覆盖 x86_64 模拟器（API 35），不计真机。

需要 Android SDK（build-tools、`platforms;android-35`、NDK、emulator、一个 x86_64 系统镜像）、JDK 和 libclang。NDK r27 不带 libclang，bindgen 要靠 `LIBCLANG_PATH` 找到一份。磁盘至少留 60 GiB；AVD 数据分区要 12 GiB 以上，否则开发宿主 APK 装不进去。

```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export PATH="$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
export CARGO_TARGET_DIR="$HOME/nsh-k090/target"
export LIBCLANG_PATH=<含 libclang.so 的目录>
emulator -avd <AVD 名> -no-window -no-audio -gpu swiftshader_indirect &
adb wait-for-device

# 6 项 TSX 测试，真实触摸与按键事件
"$HOME/nsh-k090/target/debug/nsh" test "$PWD/tests/nsh_candidate" --target android

# 另存副本在开发宿主的私有目录，拉回后交给 oracle
mkdir -p /tmp/keex-android-out
for f in $(adb shell run-as com.longbridge.nsh.host find cache/nsh-test -type f | tr -d '\r'); do
  adb exec-out run-as com.longbridge.nsh.host cat "$f" > "/tmp/keex-android-out/$(basename "$f")"
done
KEEX_NSH_OUTPUTS=/tmp/keex-android-out python3.12 -B tests/nsh_candidate/oracle_check.py

# 打包并安装（调试密钥签名，不是发行包）；APK 写到当前目录的 .nsh/out，用完删除，不要入库
"$HOME/nsh-k090/target/debug/nsh" package "$PWD/tests/nsh_candidate" --target android --abi x86_64 --run
rm -rf .nsh
```

打包 APK 不可调试，副本在 `files/nsh/dev.keex.nshcandidate/outputs/`，只能在 `userdebug` 模拟器上用 `adb root` 拉回。


## K092 独立准备（前置未满足）

同一目录级 `nsh test --trace` 现含 Lifecycle.test.tsx，注入 inactive/background/wake、条件变量屏障、组件销毁，以及私有 MemoryClipboard 的受控时钟/所有权实验。完整命令和结果见 [K092](../../adr/evidence/K092.md)；测试视口不代表原生布局。

保存完整原始 trace 后运行 `~/.local/bin/python3.12 -B tests/nsh_candidate/security_check.py --trace <日志路径>`。Rust 私有哨兵不得出现；公开 TSX 输入负控制必须出现以证明检测有效。**masked Input 的原始 trace 会包含输入值，尚未解决，不能用于真实主密码。** audit pass 不等于 TSX 安全输入通过。未修改 NSH 上游，不承诺 JS 字符串擦除或系统剪贴板保证。

## K092 Android 实验宿主

`android_host/` 是实验，不是生产宿主：`KeexActivity.java` 加 `FLAG_SECURE`、加载前传空 grants、进入最近任务时发 `keex.revoke`；清单不声明权限并关闭备份；`build.py` 把 `nsh package` 的产物重新装包（debug 签名）；`probe.py` 在模拟器上逐个系统事件核对是否撤权。命令、对照结果和限制见 [K092_ANDROID](../../adr/evidence/K092_ANDROID.md)。

## K092 Windows 实验宿主

`windows_host/` 是实验，不是生产宿主，产物未签名：`src/main.rs` 把界面字节码编入 exe（不读 `NSH_APP_DIR` 和 exe 旁的 `nsh\`，不调用 `updates::launch`），declared 与 granted 都设为空 grants，NSH 只开 `js`；`src/watch.rs` 让窗口排除出截屏录屏，并在锁屏、会话断开、挂起、最小化、前台切走时先直调 Rust `host_revoke()` 再发 `keex.revoke`；`build.py <nsh.exe> <仓库外输出目录> [--features trace]` 构建；`probe.ps1` 经 UI Automation 逐个系统事件核对是否撤权。`trace` 与 `native-only` 两个 feature 只供实测。命令、与默认宿主的对照结果、限制和 BLOCKED 项见 [K092_WINDOWS](../../adr/evidence/K092_WINDOWS.md)。

## K092 macOS / iOS 模拟器实验宿主

`macos_host/` 与 `ios_host/` 是实验，不是生产宿主，只用固定提交的 NSH 公开接口：只加载包内资源（macOS 不读 `NSH_APP_DIR`、`NSH_CHUNK_DIR`），不调用 `nsh_engine::updates::launch`，显式空 grants，在原生系统通知里直调 `rust/src/lib.rs` 的 `host_revoke()`。macOS 另把窗口设为不参与截屏录屏共享并发 `keex.revoke`；iOS 在失去活动状态时盖住窗口、把自有数据目录标记为不备份，但发不出 `keex.revoke`（`AppOptions` 没有宿主通道）。`build.py` 把 `nsh package` 产物里的界面资源装进宿主并 ad hoc 签名（不是发行签名）；`macos_host/probe.py` 逐个系统事件核对是否撤权。

```sh
cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --test host_revoke
```

`host_revoke` 改的是进程级状态，所以放在独立测试进程里。默认宿主与实验宿主的对照结果、失败项（调度中心不撤权、原生编辑菜单复制、iOS 系统截屏）、未验证项和完整命令见 [K092_APPLE](../../adr/evidence/K092_APPLE.md)。iOS 结果只来自模拟器。

## 固定输入与许可证复现

上游 `https://github.com/longbridge/nsh`，tag `v0.6.1`，完整提交 `2f51d8611677c8a6bbad937b39756e8d0cc45350`，Apache-2.0。源码与构建产物放仓库外，不复制进本目录。

```sh
git clone --branch v0.6.1 https://github.com/longbridge/nsh "$HOME/nsh-k090"
git -C "$HOME/nsh-k090" rev-parse HEAD
python3.12 -B tests/nsh_candidate/inventory.py "$HOME/nsh-k090"
```

已有克隆时用固定提交的独立 worktree，不假设克隆 HEAD 就是 tag。本次 `/tmp/nsh` HEAD 实为 `4a114852947a3ed486ad90b9d2dd22a0487a15f7`，未改它；另建 `$HOME/nsh-k090` 固定 worktree。

`inventory.py` 仅运行 `cargo metadata --locked`，要求干净固定源码；首次联网下载依赖。输出 `inventory.json`（工具链原文、锁摘要、许可证表达式计数）、两份 `*-dependencies.tsv`（完整 crate/版本/许可证/source）。gpui 独立 workspace 单列。`possible` 是按 target 过滤后，从指定运行时根沿非 dev 边（含 build/proc-macro）得到的保守可达集合；workspace feature 合并可能放大，**不是成品链接或许可证法律结论**。`no` 只对这次根/target/default feature 有效，新增 feature 须重算。gpui 未被 keex 选择，故为 `not-selected`，不意味着 MPL 可以忽略。

上游 toolchain 是滚动 `stable` 而非具体版本。本次 metadata 触发 rustup 将 stable 升为 rustc/cargo 1.100.0；具体输出与锁 SHA-256 已登记。复现优先 `RUSTUP_TOOLCHAIN=1.100.0`（需用户级预装），不冒称 1.99.1 已验证。

## K093 Web Chrome 切片复现

### 新增资料模板表单（仅 UI 预览）

四个资料导航的全局页头提供「新增」：密码对应登录信息，验证对应动态口令，证件对应证件，金融对应银行卡；设置不提供入口。当前导航即模板选择，每类只预览一种，不虚构其他资料类型。采用设计稿新增流程、U02，以及 PERSONAL_VAULT_SPEC / K068 字段字典的最小字段子集；登录沿用标准字段，动态口令保留既有凭据模型，不为其创建新领域类型。日期分别提示 YYYY-MM-DD 与卡片 YYYY-MM，不执行生产校验或转换。

所有输入初始为空，只接受合成试填，不读取已有条目。密码、种子、证件号码/日期、持卡人、完整卡号与到期月份默认遮罩；无自动揭示。生成器、二维码导入、附件未接入。保存真实禁用并就近标「未接入」，组件没有保存、写入、通知或存储 API；K003/K009 闸门保持关闭，不生成 KDBX 字段或提交。

清空按钮重置本页输入；关闭、Escape、切换导航、打开搜索、锁库、宿主撤权或会话超时均丢弃草稿。表单锁库走现有 VaultSession 撤权，不能只关闭页面。草稿仅存在短期 UI 内存，清理不声称擦除浏览器/JS 的所有副本。关闭后焦点返回新增，打开聚焦首字段，按钮和输入沿用 focusVisibleStyle。新增与搜索在全局页头同行，不再单独占用内容行；窄屏保留品牌，将「L0 合成数据」移到页标题下方，给两个操作留出空间，宽屏仍保留同行示例标签。沿用三档断点，宽屏双列表单、其余单列。

### 提醒预览（实验）

金融页资料占位区下方展示「提醒预览」，设置内「提醒中心」打开同一合成示例。所有内容明确标「示例 · 未接入」；日期、时区、周期只是静态示例，不代表已存在或已启用的提醒。查看通知文案只展开本页通用文字，不请求通知权限、不调度或投递、不调用密码库、不读写规则或持久化。离开页面即丢弃展开状态；K097–K105 仍未接入。

提醒模块局部使用浅色 `#2369c9`、暗色 `#8bbaff`，全局主题仍为翡翠绿。预览按钮可 Tab/Enter 操作并沿用 `focusVisibleStyle`；提醒中心标题接收焦点，返回或 Escape 后回到设置中的入口。沿用 720/1100 三档布局，不新增一级导航或假装已接入的完成、暂停、发送操作。

### 全局搜索（实验）

页头「搜索」通过 Tab/Enter 打开，搜索框自动聚焦，回车提交；Escape 先从详情返回结果，再关闭搜索并回到页头入口。三档布局沿用现有断点，≥1100 结果和详情双栏，窄屏详情替换结果。搜索仅请求当前已解锁库的标题摘要，复用 Worker `page`，每页最多 20 项，手动翻页；不读取字段或密码、不取整库、不改变协议。验证、证件、金融明确标为未接入，不伪造分类结果或收藏/分组/标签筛选。

密码库会话在分类切换时保留，以便在其他导航页搜索已解锁库；切换导航关闭搜索并清空详情。从证件等非密码页点结果会选中「密码」并打开详情；返回仍回到该次搜索结果，关闭搜索后显示密码列表。页头按钮展开时显示「收起搜索」及选中/expanded 状态，再次激活会关闭面板。锁库、宿主撤权或超时撤销权限并清空搜索词、结果和详情；修改搜索词或关闭搜索会使在途请求代次失效。未解锁时搜索按钮禁用并向读屏报告禁用状态；未解锁或空搜索不发请求。无结果时不显示空的密码库条目分组。仅用合成库，无远程图标、字体或新存储。

### 密码条目详情（实验）

点击或 Tab/Enter 激活任意摘要进入该条目详情；≥1100 为列表/详情双栏，关闭按钮位于详情卡内；<1100 详情替换列表，返回或 Escape 后保留搜索/分页并回到原条目焦点。详情标题接收键盘与可访问焦点，空标题显示“（无标题）”及“无”头像；标题用 NSH `focusVisibleStyle` 的 1px 描边，仅在键盘焦点时显示，指针打开不显示。

按设计稿登录信息、关联验证、提醒/历史区域组织。所有字段（含用户名）打开时均为“尚未读取”，没有自动读取；用户点“读取”才分别调用现有 `readField`，不取整条目、不改 Worker 协议。读出后移除读取按钮，展示已接入操作或就近的“未接入”标签；错误在对应字段旁显示，不再堆叠成功提示。密码提供隐藏/复制，隐藏时删除展示值，且不自动向读屏播报。锁库、撤权、超时、关闭/切换条目均清空详情；每次详情打开另设代次，旧会话/旧详情/已隐藏密码的迟到回复不再展示。清理引用不等于保证擦除 JS 字符串内存。

复制密码复用 `copySecret` 和现有 Rust 私有 MemoryClipboard 的版本/撤权策略，明确反馈“实验私有剪贴板”，**未接系统剪贴板**；其他字段复制、网站打开、详情编辑/生成、自动填充、动态口令、通行密钥、恢复码、附件、提醒和历史均如实标未接入，不伪造条目拥有这些能力。只用包内合成库，不请求远程图标或字体。

`Detail.test.tsx` 覆盖逐字段显隐/复制、返回、锁库不恢复、确定性屏障下旧回复丢弃和空标题。这里只对齐实验详情展示与最小读取，不构成 U01–U08、原生读屏或生产能力验收。

实验 UI 已对齐金融/提醒设计：五导航采用本地 Canvas 图标加文字（保留 tab-3），小于 720 底栏、720–1099 侧栏单列、1100 起侧栏双栏；验证/证件/金融分类及设置均诚实标示“未接入”，不代表相关功能已实现。

当前 Web 实现与结果见 [K093](../../adr/evidence/K093.md)：NSH Web VaultSession 经同源 Worker bridge 请求 K070 核心；原生实现单列 native.rs。只验证 Linux Chrome 156 headless，K093 为 DOING，不是生产 writer 或 Web 完整验收。需要固定 NSH CLI、wasm-bindgen **0.2.129**、wasm32 target、用户级 LLVM 与 tests/web_storage 的锁定 Node 依赖。

锁定失败统一经 `showFailure → lock → clearUi` 撤销 UI 票据、列表、搜索词/结果、编辑值、详情已读字段和密码，并显示“授权：已锁库”。终止类固定码 `WORKER_FAILED`、`WORKER_TIMEOUT`、`UNLOCK_FAILED`、当前代次的 `STALE_SESSION`/`SESSION_INACTIVE` 不降级为 `OPERATION_FAILED`；其它未知错误仍脱敏，`FIELD_NOT_FOUND`/`LOCKED_OR_BUSY` 不冒充撤权。详情和全局搜索的局部 catch 会向统一处理重抛终止错误，旧 UI 代次不能清除新会话。

普通与屏障解锁均在 `beginUnlock` 前清除旧显示。Web 的 `error`/`messageerror` 终止 Worker，并通过 Rust `onFailure` 固定码回调通知 UI，即使没有在途请求也清屏锁库；回调绑定本次 UI 代次，不能撤销更新的授权。原生没有独立 Worker 事件，后台任务失败经 Result 交付同一处理。无错误事件的 Worker 自行 `close()`/外部终止只能在下一次请求的既有 10 秒截止（open 为 60 秒）被发现，不能声称浏览器提供了即时退出通知。Worker 协议和超时时长未改。

`drive-nsh-timeout.mjs` 默认保留六个超时反例，并覆盖崩溃、WASM trap、发送失败、messageerror、静默退出、空闲崩溃/反序列化事件、错误口令、构造/ready/open 失败和畸形字段回复；可用第三参数单跑一个模式。崩溃在网络响应里的测试 Worker 中真实抛错；messageerror 与构造/发送失败通过浏览器测试替身确定性触发，不宣称模拟了浏览器进程级崩溃。每个 UI 反例断言字段/密码/列表/搜索清空、授权锁定、搜索禁用及 Worker/CDP Worker 为零，原六例的时长、旧票据、无 pageerror 断言保留。

在仓库根运行（OUT 必须尚不存在）：

```sh
PY=python3.12
export PATH="$HOME/.local/node/bin:$PATH"
L="$HOME/.local/llvm14"
export LD_LIBRARY_PATH="$L/usr/lib/x86_64-linux-gnu:$L/usr/lib/llvm-14/lib"
export CC_wasm32_unknown_unknown="$L/usr/lib/llvm-14/bin/clang"
export AR_wasm32_unknown_unknown="$L/usr/lib/llvm-14/bin/llvm-ar"
"$PY" -B tests/nsh_candidate/web_build.py
OUT="$PWD/tests/nsh_candidate/target/chrome-new-run"
CHROME=/opt/.devin/chrome/chrome/linux-156.0.8078.47/chrome-linux64/chrome \
  node tests/web_storage/drive-nsh.mjs "$OUT"
KEEX_NSH_OUTPUTS="$OUT" "$PY" -B tests/nsh_candidate/oracle_check.py
```

构建脚本支持 `--nsh` / `--wasm-bindgen`（也读 NSH_CLI / NSH_WASM_BINDGEN），生成 `.nsh/out/keex 合成实验`，自动复制 Worker 和 WASM 资源，写出哈希清单。驱动自启严格 CSP 回环服务，三样本下载和真实 RPC entry receipt 写 OUT，并测错误口令、取消、锁库旧句柄和 Worker 终止、CSP 事件；finally 关闭服务/Chrome。favicon 404 保留，CDP 可捕获，不放宽服务器策略。

Web 屏障 arm/wait 返回 `UNSUPPORTED_WEB`。Firefox/Safari/移动 Web、读屏/IME/视觉、多标签、trap 重启、在途请求中途锁库未验证；Worker 不是秘密隔离边界，下载不代表生产写入批准。

## K090 历史构建/测试复现

以下是 K090 提交 `ca8050bc4c85cd792f8f6ea4f8c26b2356589c42` 上已通过的历史命令。复验该历史结果需在该提交的独立 xeek worktree 操作；当前 Web bridge 复现使用上面的 K093 步骤，不能把下面旧包的数字算到当前 HEAD。目录入口由 `crates/nsh-cli/src/entry.rs:14–43` 约定为 `App.tsx`，`nsh.json` 没有 `entry` 键。

Web 编译还需要 clang 和 llvm-ar（上游 `website/docs/web.md:77–79`）；没有系统安装时，可仅在用户目录解包 Ubuntu 包，不用 sudo、不改全局环境。本次使用 clang 14.0.0-1ubuntu1.1：

```sh
# 在仓库外已有的下载目录执行。
apt-get download clang-14 libclang-cpp14 libllvm14 llvm-14 libclang-common-14-dev libclang1-14
mkdir -p "$HOME/.local/llvm14"
for deb in ./*.deb; do dpkg -x "$deb" "$HOME/.local/llvm14"; done
L="$HOME/.local/llvm14"
export LD_LIBRARY_PATH="$L/usr/lib/x86_64-linux-gnu:$L/usr/lib/llvm-14/lib"
export CC_wasm32_unknown_unknown="$L/usr/lib/llvm-14/bin/clang"
export AR_wasm32_unknown_unknown="$L/usr/lib/llvm-14/bin/llvm-ar"
```

包名/版本依赖 Ubuntu 发行版，以上不是跨发行版 SDK 安装器；本次实际安装/失败/输出摘要见证据。先在 keex 仓库根执行 `export KEEX="$PWD"`，然后在上游根执行：

```sh
cargo build --locked -p nsh-cli
./target/debug/nsh test "$KEEX/tests/nsh_candidate/App.tsx" --trace
./target/debug/nsh test "$KEEX/tests/nsh_candidate" --trace
rustup target add wasm32-unknown-unknown
cargo build --locked -p nsh-platform-web --target wasm32-unknown-unknown
./target/debug/nsh package "$KEEX/tests/nsh_candidate" --target web
```

`App.test.tsx` 覆盖正常导航和空态；`Denied.test.tsx` 独立打开 `Denied.tsx`，只认可两次 `ERR_ACCESS_DENIED`，DNS 失败或通用异常不算拒绝通过。两项均实跑通过，反例文本为“已拒绝 / 已拒绝”。反例使用保留的 `.invalid` 域名；权限错误地放行时仍会尝试联网，故仅在隔离的合成测试环境执行。headless 通过不等于原生宿主或浏览器权限验证。

Web 产物位于执行命令的上游 cwd：`.nsh/out/keex 合成实验`（5.5 MB），不在 xeek；打包声明 CSP 需要 `script-src 'self' 'wasm-unsafe-eval'; img-src 'self' blob: data:`。只放行 WASM 编译、不放行一般 `unsafe-eval`，符合 ADR-0008 的候选边界；浏览器实际加载与 CSP enforcement 留 K093。headless 底栏两字文本 frame 仅 16×17，可能受测量替身影响，K091 必须视觉核对，不据此声称排版通过。

## 最小声明与宿主

`nsh.json` 显式 `capabilities: {}`；不省略这个字段，无 network/openUrl/fs/clipboard/windows/host 授权。Storage 不存在单独 capability；本页完全不调用 Storage。将来只能存非敏感显示偏好（如主题），不能存条目、主密码、搜索索引、密钥或同步令牌。

`host-grants.json` 是宿主接线输入，**不会因存在此文件自动生效**。K091 实现时必须在加载前传给 Android `setGrantedCapabilities("{}")`（检查 boolean）、iOS `grantCapabilities("{}")`（处理异常），或 Rust `bundle.policy.granted = Some(Capabilities::default())`；还需逐端反例验证。此处不虚构已经实现的宿主。

不配置 `updater`，不用 dev host、不加载 `.nshpkg`/远程 TSX/外部平台插件。发行须重建/审计固定 release host，只从签名资源读 bundle；不能认为 `--release` 本身关闭所有开发入口。具体源代码与缺口见证据。

`.nsh/`、根 `target/`/`build/` 已忽略；不要暂存依赖缓存、日志、SDK、运行时下载或密钥。
