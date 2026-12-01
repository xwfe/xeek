# PR #13：输出路径与副本撤权复查

本轮起点 a29f1b3；本地独立提交，不推送。以下只记录 Linux 上可确定重现的共享 Python/Rust 路径，不声称重新完成 macOS/iOS 原生宿主、Swift 或模拟器访问验收。

## 打包输出符号链接

输入为独立的 `input.app`，输出 `output.app` 是指向不重叠目录 `valuable.app` 的符号链接，目标内有 `sentinel.txt`。两份旧脚本在检查前 resolve 输出，把链接目标交给 rmtree；仅用替身跳过 cargo 和复制二进制，真实执行删除后，两个 host 子用例均报：

```text
AssertionError: False is not true : output symlink target was deleted
Ran 3 tests
FAILED (failures=2)
```

修复选择直接拒绝输出符号链接，在 resolve、构建及删除之前退出；保留原链接和目标哨兵，不采用删除链接后继续构建的隐式行为。原有相等/父子/别名目录重叠检查保留。

## 副本输出授权与回滚

旧实现仅在整个写盘闭包开始时检查一次。测试将原写盘逻辑抽入同一辅助函数供生产和用例共用，在准备目录的阶段调用真实 `session.lock()`；修复前结果为：

```text
assertion `left == right` failed: host=false
  left: (Ok(()), true, false)
 right: (Err("STALE_SESSION"), false, true)
```

三个位置分别表示返回值、副本是否存在、旧 receipt 是否未变。补充 A 的红例在写完后、accept 前锁库，旧实现的副本和新目录仍存在，receipt 为 `new receipt`，预期则是不存在且保持 `original receipt`。这两条失败链都位于生产 save_copy 实际调用的共享写盘/accept 路径，不以仅有旧 ticket 被拒绝代替文件系统断言。

现改为逐个建目录、创建副本、写内容、写 receipt 之前都校验会话及宿主代数；副本写完再校验，跨 await 后由 accept 再校验。receipt 延后到 accept 成功后提交，并再次检查代数。尚未提交的副本由 PendingCopy 持有；在这些检查失败时回滚新副本和本次实际 create_dir 成功的目录（逆序、非递归删除），不删除原目录、碰撞副本或其它文件。回滚本身出现 I/O 错误时返回 SAVE_IO，不假称文件已清除；已开始的单次 OS 写入不具备被原子撤回的承诺。

测试覆盖准备阶段锁库/宿主撤权 2 种状态；写完后撤权矩阵为锁库/宿主撤权 × accept 前/receipt 前 × 新目录/原有目录，共 8 种状态。另覆盖正常与空字节副本、拒绝覆盖已有副本、receipt I/O 失败回滚、授权失效时不进入准备步骤。没有修改 wasm_core/JNI 导出或 Android ABI，本轮不跑 Android 凭据模拟器 probe。

## 仓库根复现命令

Python 要求 3.12；NSH 使用仓库 README 固定版本的已构建 CLI，可通过 NSH 环境变量指定路径。命令本身不依赖个人日志目录。

```sh
python3.12 -B scripts/check.py
"${NSH:-nsh}" test tests/nsh_candidate
cargo test --locked --offline --manifest-path tests/nsh_candidate/rust/Cargo.toml -- --test-threads=1
cargo test --locked --offline --manifest-path tests/wasm_core/Cargo.toml
cargo test --locked --offline --manifest-path tests/wasm_core/Cargo.toml --features passkey
cargo check --locked --offline --manifest-path tests/wasm_core/Cargo.toml --target wasm32-unknown-unknown
cargo check --locked --offline --manifest-path tests/wasm_core/Cargo.toml --features passkey --target x86_64-linux-android
# 同一个测试入口覆盖 macOS 和 iOS 两个 build.py
python3.12 -B tests/nsh_candidate/test_host_build.py
python3.12 -B -m unittest discover -s tests/secret_scan/tests -p 'test_*.py'
python3.12 -B tests/secret_scan/scan.py
```

授权注入用例可分别加过滤词 `preparing_copy_directory`、`completed_copy`，符号链接反例可运行 `python3.12 -B tests/nsh_candidate/test_host_build.py HostBuildTest.test_disjoint_output_symlink_preserves_target`。最终头门禁数字随提交交付；不把待执行命令写成通过。

## 文档可移植性

本分支（相对叠层基线 584d5be）新增/修改文档中的个人日志目录引用已改为仓库摘要、相对路径脚本和可配置复现命令。此前页面 URL 两轮的实际数字保留在 K007/K008/STATUS，不以日志目录存在作为证据。

跟踪文件路径审计可用 `git grep -n -F "$HOME"`。仍有 5 处历史绝对路径，均用 `git show 584d5be:<文件>` 核对已在基线存在，本分支未修改这些文档：

- `adr/evidence/K090.md:42,104`：上游清单命令和旧工作目录说明。
- `adr/evidence/K093.md:49,87`：旧 Python 安装路径及构建原始输出。
- `tests/web_storage/README.md:34`：旧 Python 安装路径。

按要求只列出，不扩范围改动。K007/K008 仍为 DOING，Swift 编译及 e0f029f 的 iOS 模拟器回环访问仍未验证。
