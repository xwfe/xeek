# PR #14 后续审查记录

仅本地合成实验；生产 writer、真实数据和平台验收闸门不变。任务状态以 [TASKS](../TASKS.md) 为准。涉及 [威胁模型](../THREAT_MODEL.md) A2/A3/A9 与 T1/T7/T17；不以逻辑保存成功承诺掉电安全。

## 已修复项与红例

| 项目 | 核实、修复及修复前结果 |
| --- | --- |
| #14 receipt 写后撤权仍成功 | `accept` 经 `check` 比较宿主代数，但在 commit 前；旧 commit 仅检查写前，返回前不检查。屏障置于 receipt 已写、结果未交付时，仅递增 Rust 宿主代数，断言得到 `Ok(())` 而不是 `Err("STALE_SESSION")`（1 项失败）。现在 commit 后保留 PendingCopy 回滚责任，写后与最终交付前复查；回滚恢复原 receipt 或移除本次新 receipt，并移除副本与本次新目录。旧 receipt 和原先无 receipt 均有测试 |
| A1 清理失败覆盖撤权码 | 在本次新目录放一个不属于本次保存的哨兵，令非递归删目录失败；旧结果 `Err("SAVE_IO")`，期望 `Err("STALE_SESSION")`（1 项失败）。现在回滚保留原错误，stderr 另记固定、不含路径和值的 `save-copy rollback failed: SAVE_IO`，不删哨兵。异步回滚亦采用相同错误保留方式 |
| A2 receipt 原地截断 | 用硬链接保留旧 receipt 的 inode；旧 commit 同时把旧链接内容改成 replacement（1 项失败）。现在在同目录 create_new 临时文件，write_all、sync_all 后 rename；逐步复查授权，失败删除本次临时文件。回滚恢复亦使用原子替换；覆盖正常、空内容、rename 前撤权、缺失目录。未做掉电、目录 fsync 或跨文件事务验收 |
| B1 Apple 重置代数回零 | reset 删除 epoch，而 `Store.epoch()` 缺失时为 0，扩展 `Session.current` 仅比较是否相等；缓存 epoch=0 时重置后仍相等。源码契约测试修复前因 reset 包含 `"epoch"` 删除项失败。现在先 `try Store.bumpEpoch()`，成功后再替换库且不删除 epoch；递增失败进入 catch，不改库。只验证源码契约，未动态重现 Safari 填充 |
| B2 Android 熄屏后在途解锁 | ACTION_SCREEN_OFF → LockReceiver → VaultSession.lock 只关闭当前句柄；UnlockAttempt 只检查页面取消，因此排队任务仍能开库。源码契约红例为请求未在派发线程前捕获 VaultSession.generation。现在 lock 在取得会话锁之前递增原子代数；开库前、KDF 后对比请求代数，失效关闭本次新句柄；UnlockAttempt 在开库前后及答复前也检查该代数。JVM 覆盖正常/派发前/开库中/交付前撤权 4 案，加原取消 4 案；真实 Android 熄屏广播与设备交错未运行 |
| B4 宿主打包删除无关目录 | 两脚本对独立非空输出目录删掉哨兵（两个 subtest 失败）。现在非空目录仅接受本平台脚本标记的 `.app`；无标记、错误标记或标记为链接均拒绝。保留输出符号链接和目录重叠拒绝；空目录/本脚本旧包允许替换。历史无标记包保守拒绝，不自动认领，须由操作者另选输出路径 |
| B5 Cargo target 产物来源错位 | 给定共享 CARGO_TARGET_DIR 和 Cargo 报告的可执行文件，旧脚本仍复制本地 target，两个 subtest 报 `packager ignored Cargo executable path`。现在从本次 cargo build 的 JSON compiler-artifact 选唯一宿主 executable，未报告或不唯一就拒绝；不猜测共享目录布局或回退本地旧二进制 |

源码和测试见 [native.rs](../../tests/nsh_candidate/rust/src/native.rs)、[tests.rs](../../tests/nsh_candidate/rust/src/tests.rs)、[打包测试](../../tests/nsh_candidate/test_host_build.py)、[Apple reset 契约](../../tests/apple_credentials/test_reset.py)、[Android epoch 契约](../../tests/android_credentials/test_unlock_epoch.py) 与 [JVM UnlockAttemptTest](../../tests/android_credentials/provider/src/test/kotlin/dev/keex/k007/UnlockAttemptTest.kt)。B6 按要求不处理。

### 复现与验证边界

仓库根运行；NSH CLI 必须匹配 [README](../../tests/nsh_candidate/README.md) 的固定提交与工具链，先完成其中 patched_source 准备步骤：

```sh
cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --lib -- --nocapture --test-threads=1
cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --test host_revoke
nsh test tests/nsh_candidate
python3.12 -B -m unittest discover -s tests/nsh_candidate -p test_host_build.py -v
python3.12 -B -m unittest discover -s tests/apple_credentials -p test_reset.py -v
python3.12 -B -m unittest discover -s tests/android_credentials -p test_unlock_epoch.py -v
gradle -p tests/android_credentials --offline -PkeexTrustedBrowsers=dev.keex.k007.browser:0000000000000000000000000000000000000000000000000000000000000000 :provider:testUnlockAttempt :provider:testWebCaller :provider:testFillTarget
python3.12 -B scripts/check.py
python3.12 -B tests/secret_scan/scan.py
```

Gradle 使用已有 JDK 17、Android SDK 35 与锁定缓存，无新增依赖。测试白名单值仅为编译输入，不声称通过 Rust 来源授权或设备身份验收。宿主脚本测试 mock Cargo/codesign；本机 Linux，未编译 Swift、未做 Apple 打包签名/运行和视觉验证，也未做 Android 设备广播测试。NSH 仅 headless，不证明 UI 原生安全性。

本机首次 NSH 构建因 `No space left on device` 失败，清理可再生 incremental 缓存后重跑。`hooks.py status` 对 linked worktree 返回 `GIT_LAYOUT`，但共享的真实 pre-commit 实际逐次执行完整 index 扫描；未更改 hooks/扫描器或跳过 hook。额外 `--worktree` 扫描因两个既有未跟踪依赖软链接返回 `FILE_READ`，未将其算作通过；完整 index 扫描不受该未跟踪项影响。

本批代码最终验证：native 17/17、宿主撤权 1/1、目录级 NSH 66/66（1m52s）、check.py 63/63 与 5 组基线；打包单元测试 6/6、Apple reset 源码契约 1/1、Android epoch 源码契约 1/1。Android 编译与 JVM：取消 4、撤权 4、来源转交 13、填充目标 3，`BUILD SUCCESSFUL in 18s`。这些数字是不同层次的检查，不能相加称为平台验收；后续仅文档变更不重跑未变化代码的同项检查。完整 index 扫描及真实 hook 逐提交核对，不以工作树扫描失败冒充通过。

## B3：Apple 跨进程整库覆盖风险（升级，未修复）

审查输入是 App Group 内同一份合成 `k008.kdbx`，不是两个独立输出文件。源码可达链：

- [App.swift](../../tests/apple_credentials/App/App.swift) 的 `run` 分派 `bigkdf` → `bigKdf` → `open`，先读取 `Store.vault` 快照，修改 KDF 后对同一 URL 执行 `saved.write(options: .atomic)`。
- [Provider.swift](../../tests/apple_credentials/Extension/Provider.swift) 的 `unlock` 在 `.registration` 请求中调用 `register`；后者修改扩展内的 Vault，保存到 `Store.vault`，再重开检查新凭据存在。
- [Core.swift](../../tests/apple_credentials/Shared/Core.swift) 的 `Store.vault` 对两个进程返回相同 App Group URL。两条保存路径都没有输入版本比较、跨进程锁或文件协调。各自 `.atomic` 只防止读到半份文件，不能防止后到者覆盖先到者的新内容。

反证检查：扩展写后重开的检查只验证自己刚保存的凭据；主程序 KDF 路径不检查扩展是否在它读取快照后保存过。`Session.lock` 仅清扩展进程缓存，epoch 也不是磁盘内容版本提交协议。这些措施不能否定覆盖风险。

因此代码允许“主程序读旧快照 → 扩展注册并保存 → 主程序用旧快照写 KDF”丢失新凭据，也允许反向覆盖 KDF 更新。**没有在 Apple 环境实际制造此交错，不声称已动态复现或已有用户受影响。** 注册入口还需系统提供合规的通行密钥请求及用户验证，平台运行前提见 [K008](K008.md)。

依要求升级为跨进程设计任务，本次不修改此处实现、不引入临时锁方案。建议由共享核心与 Apple 宿主负责人设计单写者/串行提交：锁或文件协调必须覆盖“读版本—重读/校验—编辑—原子提交”，冲突显式拒绝或重新编辑；不能仅在 rename 前比较哈希而留下 TOCTOU。重置、KDF 实验和扩展注册都须加入同一协议。

验收须由具备 macOS/Xcode、App Group entitlement 和 iOS 系统凭据测试环境的执行者完成：双进程双向交错、相同/不同输入版本、保存失败/取消、锁库/重置并发、进程终止与恢复；独立核对凭据与 KDF 均未静默丢失。产品/安全负责人先决定协议，再由独立审查者复核；本条不标 resolved。

仓库根只读核对入口（不是动态并发测试）：

```sh
rg -n 'bigKdf|Store.vault|saved.write|register\(' tests/apple_credentials/App/App.swift tests/apple_credentials/Extension/Provider.swift
rg -n 'static var vault|static let vault|k008.kdbx|NSFileCoordinator|flock' tests/apple_credentials/Shared/Core.swift
```
