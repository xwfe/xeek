# PR #14 后续审查记录

仅本地合成实验；生产 writer、真实数据和平台验收闸门不变。任务状态以 [TASKS](../TASKS.md) 为准。涉及 [威胁模型](../THREAT_MODEL.md) A2/A3/A9 与 T1/T7/T17；不以逻辑保存成功承诺掉电安全。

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
