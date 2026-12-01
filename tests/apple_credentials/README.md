# K008 Apple 凭据扩展合成实验

只在 iOS 模拟器上用合成库跑，不是产品代码。结果见 [adr/evidence/K008.md](../../adr/evidence/K008.md)。

- `App/`：最小主程序。把合成库拷进 App Group 容器，登记最小身份，锁库。
- `Extension/`：凭据扩展，Swift 直调 Rust 静态库。
- `Shared/Core.swift`：C ABI 的 Swift 包装和两边共用的容器、日志、Keychain 探针。
- `build.py`：编 Rust 静态库、生成合成库（KDBX 4.1）、编译并 ad hoc 签名两个包。
- `site.py`：本机合成网站（443/80，自签证书），核对填进来的密码和通行密钥。

## 复现

需要 Xcode（iOS 模拟器 SDK）、Rust 的 `aarch64-apple-ios-sim` 目标、`keepassxc-cli` 2.7.12 在 `PATH` 里。

```sh
python3.12 -B tests/apple_credentials/build.py            # 加 --skip-core 跳过 Rust
xcrun simctl install <设备> tests/apple_credentials/build/KeexK008.app
python3.12 -B tests/apple_credentials/site.py &           # 先生成证书
xcrun simctl keychain <设备> add-root-cert tests/apple_credentials/build/site/ca.pem
xcrun simctl launch <设备> dev.keex.k008 -k008 enable     # 在系统弹窗里点启用
xcrun simctl terminate <设备> dev.keex.k008
xcrun simctl launch <设备> dev.keex.k008 -k008 register -k008pw <build.py 里的合成主密码>
xcrun simctl openurl <设备> https://login.k008.localhost/
```

主程序只在启动时读 `-k008 <动作>`，换动作要先终止再启动。动作：`reset`、`register`、`stale`、`one`、`lock`、`clear`、`state`、`enable`、`keychain`、`bigkdf`、`probe`。事件日志在 App Group 容器的 `events.log`，扩展进程的镜像列表在 `extension-images.txt`。

`--entitlements` 默认是 `section`（只放 `__TEXT,__entitlements` 段）。`both`（段和 `codesign --entitlements` 都带）实测会让 ad hoc 包在模拟器上启动失败；`codesign`、`none` 没试。
