# keex 项目契约

## 当前目标、要求与验收标准

目标：在 L0 合成实验中验证 KDBX 4.1 无损读写和 NSH + TSX / Rust 跨端方案，为中文、本地优先的个人数据保险柜打基础。**生产写入仍关闭**；K010 生产骨架须等 K009（writer 裁决）和 K094（GN 迁移裁决），两者不能相互替代。

- **先核对再领取。** `git fetch origin`、`git status --short --branch`、`git rev-parse HEAD`；只从 [TASKS](adr/TASKS.md) 领一个依赖满足的小项，证据写 [STATUS](adr/STATUS.md) 及对应任务证据。#11/#15 已进 main，K093 的 #12 和原生实验的 #13 也已随之进入 main；不重复重放。若 [#16](https://github.com/xwfe/xeek/pull/16) 仍开放，先核对分支上的 Apple 重置撤权与另存 receipt 回滚证据，不因 PR 合并勾选平台验收。
- **K003 → K009（writer）。** 先按 [保留补丁验证](tests/rust_preservation/README.md) 跑 `python3.12 -B tests/run_python_tests.py --suite oracle --pattern test_official_keepass.py -v` 与 `python3.12 -B tests/rust_preservation/merge_probe.py`。登记的合成样本须通过预期断言；探针通过只说明能稳定复现已知缺陷。候选须用保存、重开及独立 oracle 证明历史顺序、附件引用和冲突处理无损；补齐官方富功能、KeeAgent、移动端样本与旧格式策略，待 K002/K069 和独立裁决解阻后才考虑放开写入。
- **K091/K107 → K092/K094（原生）。** 先按 [K107](adr/evidence/K107_ANDROID_TALKBACK.md) 在 Android 单输入框验证双停靠，再修复并复测空值、有值、遮罩、中文组字和焦点恢复；TalkBack 对一个可编辑控件只停靠一次。跑 `cargo test --locked --manifest-path tests/nsh_candidate/rust/Cargo.toml --lib -- --nocapture --test-threads=1`，要求 0 失败；按 [AC-NSH](adr/ACCEPTANCE.md) 逐端验中文输入、读屏、撤权与发行签名。K007/K008 的凭据扩展另需真机、发行权限和独立安全复核；headless、模拟器与 debug 签名不解阻。K106 的 Apple 跨进程写入协调须先完成 macOS 双进程交错验证并等 K009。
- **K070/K071 → K093，K072 同步另验。** 按 [K093](adr/evidence/K093.md) 的构建与浏览器命令复跑，要求另存副本经 oracle 对照，锁库/取消后旧句柄拒绝、Worker 归零、严格 CSP 无违规；补齐 Firefox/Safari/移动 Web 和多标签反例。同步按 [K072](adr/evidence/K072.md) 验证条件提交和授权撤销，OneDrive 需专用测试账号，不用 WebDAV 结果代替。
- **本地文档门禁。** 若 `python3.12` 不在云端 PATH，用 `~/.local/bin/python3.12`；`python3.12 -B scripts/check.py` 须全部通过。准确暂存后跑 `python3.12 -B tests/secret_scan/scan.py` 和同命令加 `--worktree`，两次都须退出 0 且 `finding_count=0`；缺依赖按 [扫描说明](tests/secret_scan/README.md) 安装锁定 wheel，不绕过扫描。最后 `git diff --cached --check` 无输出。以上不是平台或发行验收。

## 产品与语言

- 默认使用简体中文。界面、交互提示、设计稿、实施文档与面向用户的说明均中文优先；协议名、代码标识符、品牌名和用户原始数据不强行翻译。
- UI 只呈现当前操作所需信息，优先通过结构、控件状态和交互表达；提示简短且就近，详细说明按需展开，不用堆叠文字弥补交互问题。
- 产品名统一为 `keex`，定位为中文、本地优先的**个人数据保险柜**（ADR-0006），密码管理仍是安全基础。具体 KDBX 文件仍称“密码库”，统一用“主密码”“动态口令”“通行密钥（Passkey）”“SSH 代理（SSH Agent）”。条目密码不能称为主密码。
- 一级导航固定为：**密码、验证、证件、金融、设置**，顺序不可变。手机使用底部导航；宽屏使用同顺序侧栏，不额外创造一套信息架构。
- 生成器是新增/编辑密码的工具；安全检查、同步、备份、提醒中心与通知渠道属于设置。SSH 代理配置属未来桌面应用，手机的设置里不出现代理入口。收藏、分组、标签是筛选，不是一级导航。
- 当前目标包含 Android、iOS（含平板）、macOS、Windows 与独立验收的 Web 客户端（ADR-0008）。主 UI 目标为 NSH + TSX，共享 Rust 核心，移动系统扩展继续 Swift/Kotlin；K090–K094 的迁移门槛 GN 通过后进入生产骨架。停止扩大 Flutter/ForUI 主 UI 路线，保留既有实验与证据。Web 通过 K093 验证 NSH + WASM/Worker，仍须 K070–K072 和 GW0–GW2；不因四端编译成功取消 Web 或安全要求。Linux、小程序及桌面 SSH/浏览器扩展/全局自动输入/CLI 仍属后续。
- KDBX 是资料、关系、维护规则与附件的唯一权威密码库。新建目标为官方当前最新 **KDBX 4.1**（2026-10-16 复核），不是 Vaultwarden/Bitwarden 后端，也不另建明文业务主库或私有主密码库。
- 金融账户不等于卡，号码不等于 SIM/eSIM 配置，订阅不等于付款卡；类型与分组/导航正交。新领域字段、关系、生命周期按 ADR-0006 和 PERSONAL_VAULT_SPEC 实施，保留五导航，新增二级分类与全局筛选。金融涵盖账户、卡片、电子钱包、证券账户、订阅及其他金融资料；不改既有 bank 路由/类型 ID。
- 首版只管理资料与用户确认的维护事项；不转账、自动充值、银行抓取、直接安装 eSIM、云 OCR 或给大模型开放全库。余额/限额/服务状态是带来源和时间的手工记录，不冒充实时结果。
- 必须保留 KeeAgent 数据无损（SSH Agent 本身归未来桌面应用）、动态口令、通行密钥、系统自动填充、离线使用及现代密码管理器基础功能。按能力和阶段交付，不静默删掉难做的功能。
- iOS 与 Android 同期设计及原生能力验证；WebDAV 与 OneDrive 同处云同步交付阶段。细化契约见 ADR-0002/0003/0004，不再沿用“iOS、OneDrive 一律以后再做”的旧顺序。
- 系统提供者、记录识别、可签名、本地持久化和远端同步是不同状态。创建通行密钥先完成本地持久化再返回；不能只保存不可导出设备 key alias 就声称可跨设备同步。
- UI与日常功能完善优先参考Bitwarden iOS/Android的成熟交互，但保留keex五项导航、中文、KDBX与本地优先边界；采纳/不采纳清单见 `adr/design/BITWARDEN_MOBILE_REFERENCE.md`，不照搬账号、品牌和服务端模型。

## 安全与实现

- 明确输入契约和失败路径，只为实际可恢复的故障增加兜底；避免层层默认值、重复校验、静默吞错和无依据的兼容分支。新增抽象须解决当前问题，审查时主动删减冗余。
- KDBX 写入库选型先过无损往返测试。官方标为实验性或仅宣称支持 KDBX4，不构成生产写入依据。未通过则保持只读，不接入真实用户库。
- 不自行设计密码算法、内层保护流、短 PIN 主密钥替代方案。不得把敏感字段明文放入公开 KDBX 头部、日志、未加密缓存、统计服务、浏览器持久存储或测试截图。Web 可选缓存仅存经验证的密文；主密钥、等效解锁材料和所有同步认证秘密（包括短期/长期令牌）不得持久化到浏览器，短期 OAuth 事务材料另按 ADR-0007 审查。
- NSH 主 UI 只调用最小类型化接口；不向 JS 发送完整解密库或长期密钥。Swift/Kotlin 凭据扩展直调 Rust，不依赖 NSH/QuickJS。明确设置宿主 capability 白名单，普通 NSH Storage 不存秘密；原生生产包只带经签名交付的固定 UI 代码，不执行远程 TSX/OTA/可执行插件。敏感输入、异步回调与消息队列按 ADR-0008、THREAT_MODEL T17 验证。
- 锁库必须撤销解密/填充/签名授权；不能只遮住 UI。生物识别只负责本机安全解封，不是找回主密码。无“忘记主密码一键重置”。
- 默认离线，不访问第三方图标、字体或泄露查询服务。联网同步及在线安全查询均须主动启用；Web 静态包获取/授权涉及的明确例外见 THREAT_MODEL T8 与 ADR-0007，不得宣称首次打开网站也完全不联网。
- 关系、提醒与业务状态不能绕过 VaultSession/epoch。通知只含最小调度信息和通用文本；所有资料可添加提醒。邮件/Webhook 等为显式启用的受控内置渠道适配器，可选独立 Relay 不读 KDBX；Web 关闭页面后的提醒不在本地首版承诺中。浏览器解锁整库不等于按字段密码学隔离。
- 不出现“军工级”“100% 安全”“剪贴板粉碎”“一键修复网站密码”“TLS 即端到端加密”等不实承诺。未接入、未检查、不支持必须如实显示。
- 原始导出 `adr/design/stitch_/` 和 `adr/design/stitch_.zip` 保留不改；中文修订稿位于 `adr/design/zh-CN/`，这是后续 NSH/TSX 实现的信息架构与交互基准，不能机械转换组件。
- 方案目录中的类型/接口/目录树是拟定契约，不代表代码已存在。不得把 HTML 演示或框架编译成功当成生产客户端、安全实现或真实测试完成。

## 开发与交接

云端或新克隆先读 `docs/CLOUD_HANDOFF.md`，运行 `python3 -B scripts/check.py`；项目不依赖 GLD 或某个模型宿主，使用当前环境可用的文件、终端与 Git 工具。

先读 `README.md`、`adr/IMPLEMENTATION_PLAN.md`、`adr/TASKS.md` 和 `adr/REAL_DATA_RULES.md`；客户端选型先读 `adr/0008-nsh-unified-clients.md`；新领域和 Web 另读 `adr/0006-personal-data-vault.md`、`adr/0007-web-vault-client.md`、`adr/PERSONAL_VAULT_SPEC.md`、`adr/PERSONAL_VAULT_PLAN.md`。涉及秘密、授权、联网或跨进程的改动对照 `adr/THREAT_MODEL.md`，能力显示按 `adr/CAPABILITIES.md` 的状态规则。主任务状态只在 TASKS 维护，STATUS 记录进展与历史；每次仅领取明确任务及其依赖，交付代码、测试、证据、限制，并同步状态。不得仅因写了代码就勾选验收。

本仓库只用 `xwfe` 身份提交：仓库级 `user.name=xwfe`，`user.email` 为 xwfe 的 GitHub noreply 地址；不得依赖云端环境默认身份，不改全局 Git 身份。每个独立变更按合理粒度提交。推送窗口、PR 数量与推送前回归门禁见 [docs/HANDOFF.md](docs/HANDOFF.md)；推送、部署和历史改写分别遵守当前授权。

所有 PR 描述与提交信息都要简洁直接，避免冗长密集。

协议兼容性、加密写入、权限、数据迁移由独立审查者复核。新增第三方库要记录许可证、固定版本、维护情况与替换边界。不要未经请求安装工具链、初始化 Git、提交或发布。
