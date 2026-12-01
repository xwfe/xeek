# 接手规范：目标、要求与验收

更新：2026-12-01。本文件是接手者执行工作的唯一操作入口：每项工作写明目标、要求、验收；任务状态只在 [TASKS](../adr/TASKS.md) 维护，进展与历史在 [STATUS](../adr/STATUS.md)，每项的命令与结果在 `adr/evidence/Kxxx.md`。本文件不另建状态表，也不替代任何 ADR 或验收标准。

阅读顺序：本文件 → [AGENTS](../AGENTS.md) → [README](../README.md) → [实施路线](../adr/IMPLEMENTATION_PLAN.md) §3 → [TASKS](../adr/TASKS.md) 状态表 → 当前项的证据文件。涉及秘密、授权、联网或跨进程的改动再对照 [THREAT_MODEL](../adr/THREAT_MODEL.md)；能力显示按 [CAPABILITIES](../adr/CAPABILITIES.md)；真实数据分级按 [REAL_DATA_RULES](../adr/REAL_DATA_RULES.md)。

## 1. 目标

keex 是中文优先、本地优先的个人数据保险柜：以 KeePass KDBX 为唯一权威库，管理密码、验证凭据、通行密钥、证件、金融账户与维护事项。架构为 NSH + TSX 主界面、共享 Rust 核心，覆盖 Android、iOS、macOS、Windows 与独立验收的 Web（[ADR-0008](../adr/0008-nsh-unified-clients.md)）。

当前阶段是 P0 合成实验（L0）：没有生产客户端，**KDBX 写入闸门关闭**，NSH 从 K090 迁移验证开始。

发布分层与门槛见 [实施路线 §1–§2](../adr/IMPLEMENTATION_PLAN.md)：GN（K090–K094）只批准 UI/宿主迁移；G0–G5、GV0–GV2、GW0–GW2 与 K089 才是发行门槛；移动试用版与桌面资料版可分批发布，但缺平台或路径不得标“完整跨端”。验收场景的完整标准在 [ACCEPTANCE](../adr/ACCEPTANCE.md)（AC-KDBX、AC-SAVE、AC-SECRET、AC-SYNC、AC-CREDENTIAL、AC-UX、AC-PERF、AC-VAULT-*、AC-WEB、AC-NSH），本文件只引用编号，不复制。

每个 K 任务的目标、要求与验收以 [TASKS](../adr/TASKS.md) 对应行和 [专项计划](../adr/PERSONAL_VAULT_PLAN.md)、[提醒计划](../adr/REMINDER_PLAN.md) 为准；领取时按 TASKS 末尾的证据模板填写。

## 2. 硬性约束

### 2.1 产品契约（违反即返工）

- 默认简体中文；产品名 `keex`；一级导航固定为密码、验证、证件、金融、设置，顺序不可变，手机底部导航、宽屏同序侧栏。
- KDBX 是资料、关系、维护规则与附件的唯一权威库；不另建明文业务主库或私有主密码库。新建目标为官方当前最新 KDBX 4.1。
- 术语：统一用“主密码”“动态口令”“通行密钥（Passkey）”“SSH 代理（SSH Agent）”；条目密码不称主密码；银行不等于卡，号码不等于 SIM/eSIM 配置，订阅不等于付款卡。
- 首版只管理资料与用户确认的维护事项：不转账、自动充值、银行抓取、直接安装 eSIM、云 OCR、向大模型开放全库。余额/限额是带来源和时间的手工记录，不冒充实时结果。
- 不出现“军工级”“100% 安全”“一键修复网站密码”等不实承诺；未接入、未检查、不支持必须如实显示。方案目录里的类型/接口是拟定契约，不代表代码已存在；HTML 原型或框架编译成功不算功能完成。
- `adr/design/stitch_/` 与 `stitch_.zip` 原样保留不改；中文修订稿在 `adr/design/zh-CN/`，不能机械转换组件。
- 范围外（后续，不在当前批次）：Linux、小程序、桌面 SSH Agent / 浏览器扩展 / 全局自动输入 / CLI（TASKS 中标“桌面增强”的任务）。

### 2.2 安全与数据规则

- 只用 L0 合成数据（[REAL_DATA_RULES](../adr/REAL_DATA_RULES.md)）：真实密码库、真实主密码、真实个人资料不进入仓库、CI、日志、浏览器截图、测试输出或对话。公开样本口令只用于对应合成样本。
- 不把敏感字段明文放入公开 KDBX 头部、日志、未加密缓存、统计服务、浏览器持久存储或测试截图。Web 可选缓存只存经验证的密文；主密钥、等效解锁材料和同步认证秘密不持久化到浏览器。
- 锁库必须撤销解密/填充/签名授权（epoch），不能只遮 UI；锁库后旧 handle/旧票据的读取、复制、签名都要拒绝。NSH 只调用最小类型化接口，不向 JS 发送完整解密库或长期密钥。
- 扩展与主应用之间只有一个写者；合并不按时间戳静默取胜。
- 默认离线；联网同步与在线查询须主动启用。默认不访问第三方图标、字体或泄露查询服务。
- KDBX 写入闸门关闭：keepass-rs 补丁未通过无损裁决前，只读，不接真实用户库；不自行设计密码算法、内层保护流或短 PIN 主密钥替代方案。
- 新增第三方库要登记许可证、固定版本、维护情况与替换边界（锁文件 + 证据；NSH 依赖统计见 [K090](../adr/evidence/K090.md)）。

## 3. 开发与验证门禁

### 3.1 每次开始

从仓库根执行，全部通过才继续：

```sh
python3.12 -B scripts/check.py
```

云端若 `python3.12` 不在 PATH 且已安装到用户目录，以下命令用 `~/.local/bin/python3.12`。基线命令只覆盖 5 组标准库检查，**不代表**生产或平台能力验收。更换分支后先 `git status --short --branch` 与 `git rev-parse HEAD`，确认工作树和基线。

### 3.2 提交前（任何改动）

1. `python3.12 -B tests/secret_scan/scan.py`（扫描完整暂存区）与 `python3.12 -B tests/secret_scan/scan.py --worktree`。依赖未装时报 `DETECTOR_INIT`，按 [扫描说明](../tests/secret_scan/README.md) 用 `--require-hashes --only-binary` 安装锁定依赖到 `tests/secret_scan/.deps`，不绕过 hash、不换版本。扫描依赖无法安装时不能声称已通过，交付中如实写“未运行”。
2. 本仓库 pre-commit 钩子用 `python3.12 -B tests/secret_scan/hooks.py status` 查看；未安装时手动跑第 1 条，交付时写明。
3. 提交身份：作者与提交者都必须是 `xwfe <213145703+xwfe@users.noreply.github.com>`（仓库级 `user.name=xwfe`）。不依赖云端默认身份，不改全局 Git 配置；克隆环境只有默认身份时用本次命令的 `-c user.name=xwfe -c user.email=...` 提交，并在交付中注明实际 `git log --format='%an <%ae> | %cn <%ce>'` 输出。出现 `xwgit@outlook.com` 或其他身份的提交不得进入 main：在合并前于该 PR 分支上 rebase/cherry-pick 重写为 noreply 身份。

### 3.3 按改动范围追加（全部本地通过才进入推送窗口）

以下命令与前提以各目录 README 为准；NSH 固定提交为 v0.6.1 `2f51d8611677c8a6bbad937b39756e8d0cc45350`（K090），wasm-bindgen 0.2.129；不要用 `/tmp` 下的滚动源码或其他版本冒充。

| 改动范围 | 追加门禁 |
| --- | --- |
| 仅文档/adr/tests 说明 | 3.1 + 3.2 |
| `tests/nsh_candidate/rust` 或 NSH 桥接 | `cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --lib -- --nocapture --test-threads=1`；`nsh test` 全部用例（命令见 [README](../tests/nsh_candidate/README.md)）；`cargo check --locked --target wasm32-unknown-unknown` |
| `tests/wasm_core`、KDBX 核心、补丁 | 原 oracle/回归套件（数量以 `tests/kdbx_oracle/README.md` 为准）、补丁证据规定的反例；KDBX 写回仍受闸门约束 |
| Android 宿主/桥 | [K091_ANDROID](../adr/evidence/K091_ANDROID.md)、[K092_ANDROID](../adr/evidence/K092_ANDROID.md) 的 APK 构建与模拟器步骤；debug 签名不作发行证据 |
| Apple 宿主/桥 | macOS + Xcode：`nsh test --target macos`、`--target ios`、`nsh package`；真机/iPad/签名结果单列 |
| Web Worker/页面 | `web_build.py` 构建 → `tests/web_storage/drive-nsh.mjs`（严格 CSP 回环）→ `oracle_check.py` → `security_check.py`；浏览器矩阵按 K070/K071/K093 证据补 Chrome/Firefox/Safari |
| 秘密扫描规则/锁文件 | `python3.12 -B -m unittest discover -s tests/secret_scan/tests -p 'test_*.py'` 全量 |

缺 SDK、模拟器、真机、签名或授权时，记录具体未运行项与解除条件，不用交叉编译、headless 或其他平台结果替代。安装工具链需当前环境允许；本仓库不要求 GLD 或某个模型宿主。

## 4. 推送、PR 与合并

### 4.1 推送窗口

- xwfe 账户的推送由协调方（Poke，bot-873e6589ff244a71a4da3777707eb2b3）放行，账户级约每 3 小时一个窗口；窗口外只本地提交、跑门禁、攒批，**不推送**。
- 一个窗口只推协调方点名的分支，一次 `git push`；不推未点名的分支，不做探测性/WIP 推送，不重跑 CI。
- 推前 `git fetch`，确认远端目标分支未动；动了则在本地 rebase/merge 后重跑 §3 全部门禁再推。
- 不合并 PR、不发布 Release、不部署生产、不 force-push、不改写已推送历史；这些都由 xwfe 决定。

### 4.2 PR

- 同一时间只保留一个以 `main` 为目标的 PR；不按功能拆 PR。叠在在途 PR 上的实验分支（如 K093）以该分支为 base，写明依赖，随下层合并后改 base 为 `main`。
- PR 描述写：头 SHA、推送时间（UTC）、§3 各门禁的实际数字（测试数、通过/失败/忽略、扫描 finding_count）、与上游不一致且未声明的行为、已知限制与未验证平台。
- 远端 CI 未启动（计费/额度）时看一个任务的标注确认即可，不重跑；以本地门禁为准，报告中写明 MSRV/Windows/macOS 等未验证项。
- 自动审查（Devin Review 等）每条逐一判定 resolved/rejected/escalated；属实的先写能复现的测试（修复前失败），再修，随下一个窗口推送；超出当前 PR 范围的立新 K 编号进 TASKS。
- 合并需要 xwfe 本人 OK，且有独立审查结论与本地门禁结果；PR 作者自审或自动审查通过不等于可合并。xwfe 合并后，关闭本 PR 声明替代的旧 PR（流程同 [PR #11](https://github.com/xwfe/xeek/pull/11)）。

## 5. 交付与证据

- 每项交付：代码、测试、证据、限制，同步 TASKS 状态与 STATUS 进展；状态只用 TODO/DOING/REVIEW/DONE/BLOCKED，BLOCKED 写解除条件。不得仅因写了代码就勾选验收。
- 证据写 `adr/evidence/Kxxx.md`，按 TASKS 末尾模板：输入版本、修改范围、命令/环境、正常与失败结果、未运行项、安全/兼容限制、回滚方法、审查人/模型与结论、下一项任务。
- 只提交可复跑输入（脚本、锁文件、样本、摘要），不提交本机日志、依赖缓存、SDK、构建产物、运行时下载或密钥；截图/日志作为会话附件交付。
- 诚实标注：未运行、未验证、仅模拟器/debug/未签名、仅 Linux headless，都要写明；不把“编译通过”“原型可点”“某候选可解锁空库”当成功能完成。

## 6. 当前工作与下一步

状态以 TASKS 为准；下表只固定每项的目标、要求、验收与当前阻塞，完成后从本表移除并在 STATUS 记录。

### 6.1 在途（先核对远端）

- #11/#15 已进 main，K093 的 #12 与原生实验的 #13 也已随之进入 main；不重复重放，也不以合并代替平台验收。
- [#16](https://github.com/xwfe/xeek/pull/16) 是 Apple 重置撤权与另存 receipt 回滚的合成实验跟进，以实际 PR 头为准。证据与已知限制见 [STATUS](../adr/STATUS.md) 的「合成另存双回滚与已知限制」；K106/K107 按 [TASKS](../adr/TASKS.md) 的前置认领。

以下为 #11 合并前的历史验证记录，不是当前待合并清单。

| 项 | 目标 | 要求 | 验收 | 当前状态与阻塞 |
| --- | --- | --- | --- | --- |
| [PR #11](https://github.com/xwfe/xeek/pull/11) NSH 栈重放 | 在最新 `main`（46b5a94）上以 noreply 身份重放 K090–K092 旧栈，合入后替代 #1 #2 #4 #6 #8 #9 #10 | 树与 `git merge-tree origin/main 8bc37ba` 一致；14 个提交作者/提交者均为 noreply；不改写已推送历史以外的内容 | `scripts/check.py` 63 tests OK、5 组基线；`nsh test tests/nsh_candidate` 通过；index 秘密扫描 `finding_count=0`；Devin Review 无遗留 | 已批准，等 xwfe 合并；旧 PR 在 #11 合并后关闭 |
| [PR #12](https://github.com/xwfe/xeek/pull/12) K093 Web | NSH Web Worker 超时与撤权、实验页 UI 对齐（金融导航、详情逐字段读取、全局搜索、提醒/模板预览） | 失败统一 `showFailure → lock → clearUi`；Worker 锁库时 epoch 加一并终止；超时 ready/RPC 10 s、open 60 s；只用 L0；Worker 不是秘密隔离边界，不宣称字段级隔离 | `nsh test` 56/56（584d5be）；`check.py` 63 tests；浏览器反例 18/18（超时、崩溃、trap、发送失败、messageerror、静默退出、空闲崩溃、错误重解锁、构造/ready/open 失败、畸形回复），每项 `workers=0`、`pageErrors=[]`；三样本下载副本 oracle 5/5；CSP 违规 0 | 远端头 584d5be（含 3 个 Devin Review UI 修复 ae41c4a/e4020c5/cbf4444 与表单/布局）；与 #11 一起合并，等 xwfe OK |
| 第三叠层 `devin/1796000000-k007-k008-k092-url`（基于 584d5be；头以远端为准） | K007 Android Autofill/CredentialProviderService、K008 Apple 凭据扩展、K092 URL 解析的合成实验 | 原生独立实验，不加载 NSH/QuickJS；锁库/撤权后拒绝；创建凭据先本地持久化再返回；只用 L0 | 与上游/参考客户端的互通样本；Android 14+ 真机 Passkey；Apple 真机 entitlement 与冷启动；K092 AC-NSH 矩阵 | 独立审查已批准全范围 f98c85c..1ed5f04，无 must-fix。模拟器通行密钥组连续 20 轮 7/7、整套连续 10 轮 30/30，叠层上另完整一轮 30/30；NSH 58/58；仅 debug 构建，无真机/发布签名；**原因未明的 ANR**（疑似 `VaultSession.unlock` 持对象锁跑 KDF，主线程 fill/credential/respond/screen-off 等待）须先定位并修复或给出替代设计并复测，再报 xwfe 合并。非阻塞跟进：autofill 与 passkey 端口不一致、尾部控制字符、K008 NSLog、Android 无空闲锁 |

Passkey 连环失败已定位为 Autofill 抢焦点与 Gboard 输入时序，修复后通过（见 [STATUS](../adr/STATUS.md) 2026-11-29 之后的记录与第三叠层证据）。PR 描述必须披露上述 ANR 与非阻塞跟进项。

### 6.2 开放项（按领取顺序；依赖未满足的只做不依赖其结论的准备）

| 项 | 目标 | 要求 | 验收 | 阻塞 |
| --- | --- | --- | --- | --- |
| K007/K008 剩余 | Android 14+ 真机 Passkey 创建/认证/取消/管理；Apple 凭据扩展真机冷启动/授权/失败/并发写 | 区分“存储保留/创建/认证/跨客户端互通”；先持久化再返回；来源/包名签名校验；锁库撤权 | AC-CREDENTIAL；K052/K053；真机与发布签名证据 | 缺真机、Apple 开发者账号/证书、Android 真机；iOS 仍暂停 |
| K092 剩余 | 四端敏感输入、异步取消/过期回调、后台/锁屏/休眠/多窗口撤权、剪贴板策略、安装签名 | 不承诺 JS/原生输入零副本；masked TSX 输入原始 trace 泄漏（[K092 §3](../adr/evidence/K092.md)）必须先解决或如实降级 | AC-NSH 全矩阵；每端真实签名/权限结果单列 | 依赖 K091 各端；unsigned/debug 不作发布证据 |
| K091 剩余 | 四原生端相同五导航/列表/字段编辑原型，1k/10k、中文 IME/键盘/读屏 | 只按需传字段；合成解锁→单字段修改→保存→oracle 对照→锁库；不复制 writer | AC-NSH；各平台独立留证；Linux-headless 不计任一端 | iOS 暂停（缺组件与真机）；macOS 已有模拟器切片，待人工走流程与视觉/IME/读屏；Windows 缺 SDK/签名；GN 前置 |
| K093 剩余 | NSH HTML/WASM + Rust Worker 的浏览器验收 | 复用 K070/K071 比较器；不降低 KDF；不增加浏览器持久秘密；不以 native runner 结果替代 | 固定 Chrome/Firefox/Safari；中文/读屏/严格 CSP/自托管资源、取消/Worker 重启/多标签/文件保存均有反例 | 未验证：多标签、Worker trap 重启、在途中途锁库、Firefox/Safari/移动 Web、读屏/IME/视觉、favicon 404（非 CSP）；K070/K071 未 DONE |
| K070 剩余 | 浏览器 KDBX 运行时补手机/手机浏览器与 Safari Worker 重建停顿 | 固定浏览器/候选版本；KDF/保存/取消/Worker/峰值内存有证据；不可用项明确阻塞 | GV0 证据 | 手机与手机浏览器缺；Safari 停顿原因未查清 |
| K071 剩余 | 浏览器文件/密文缓存/配额/单写者/恢复补真机与 HTTPS | Chrome/Firefox/Safari 逐项；下载不冒称写回 | GV0 证据 | 授权后写回真实文件需人点；官方 Firefox、Safari 杀进程/下载/隐私模式、真机、HTTPS 未测 |
| K072 剩余 | WebDAV/OneDrive 浏览器条件提交 | 个人/工作账号矩阵；取消/撤销/续传/上传 URL 保密；CAS 不明不覆盖 | GW0 证据 | OneDrive 全部（需专用测试账号）；Nextcloud 等真实服务、HTTPS、上传中断探测未测 |
| K001/K002/K068 | 人工独立复核威胁模型、合成样本/oracle/扫描、字段契约 | 由人复核协议兼容性、加密写入和权限结论；同型号模型复核不算 | REVIEW → DONE | 等待人；不得自行改判 |
| K003/K009 | writer 选型裁决 | 收口官方 KeePass/KeeAgent/手机客户端样本、参数组合、`_merge` 与旧格式写回；补丁库保持反例与 oracle | K009 有明示批准/阻塞；Rust 未达标则只读并另作替代决策 | 依赖 K002/K069；**写入闸门保持关闭**，GN 不替代本裁决 |
| K094/GN | NSH 迁移独立评审 | 四原生端与 Web 证据、K007/K008 独立复核、维护成本与未支持能力逐项裁决 | AC-NSH 判定通过/阻塞；有阻断项继续合成实验、定位修复或另作选型 ADR，不自动双 UI | 依赖 K091/K092/K093 + K007/K008；iOS 缺证据即阻塞 |
| K010 起 | 生产骨架与业务 | 见 TASKS K010–K105 各行；K010 同时依赖 K009 与 K094 | G1：保存失败不丢库、旧 epoch 无权输出、无秘密落盘 | **未到领取条件**；不得提前建生产目录或双轨 UI |

## 7. 失败路线与降级

按 [实施路线 §5](../adr/IMPLEMENTATION_PLAN.md)：NSH 硬性场景失败保留失败样本 → 定位宿主/框架修补成本 → 更新 GN；超出可维护范围另作选型决定，不自动恢复双 UI，也不放宽权限、CSP 或锁库语义换“跑通”。KDBX 失败维持只读；Passkey 互通失败只保留资料并关闭新建/签名；同步缺条件提交保留双方和冲突副本；扩展内存不足不降低用户 KDF。所有降级必须可见、可解释，不伪装通过。
