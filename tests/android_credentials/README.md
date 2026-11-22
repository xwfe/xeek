# K007：Android 系统自动填充与凭据提供服务合成实验

Kotlin 的 `AutofillService` 和 Android 14+ 的 `CredentialProviderService`（密码，以及只收白名单浏览器来源的通行密钥样例）直接经 JNI 调共享 Rust 核心（`tests/wasm_core`），不加载 NSH、QuickJS 或 Flutter。只用合成库和 debug 签名包，不是生产提供者。结果与限制见 [K007 证据](../../adr/evidence/K007.md)。

| 目录 | 内容 |
| --- | --- |
| `provider/` | 填充服务和凭据提供服务：核对来源、锁库时只给解锁入口、选中后才取密码或签名；新建通行密钥先保存库再答复 |
| `client/` | 被填充的登录页和经系统凭据管理器登录的页面（通行密钥这一半里它同时充当依赖方，自己验签），一份代码出三个包：普通 App、白名单里的实验浏览器、没有任何条目的包 |
| `build.py` | 编 Rust 动态库（带 `passkey` 特性）、用 KeePassXC 生成 KDBX 4.1 合成库、出四个 debug 包 |
| `probe.py` | 装进模拟器，经系统自动填充界面和系统凭据管理器界面逐项核对；后面跟几个词就只跑名字里都带这些词的用例 |

## 运行

需要 JDK 17、Gradle 8.11.1、Android SDK（平台 35、Build Tools 35.0.1、NDK）、rustup 的 `x86_64-linux-android` 和 `aarch64-linux-android` 目标、`keepassxc-cli` 2.7.12、`~/.android/debug.keystore`，以及一台已启动的模拟器。

```sh
export ANDROID_HOME=~/Android/Sdk
export PATH=~/.local/gradle/gradle-8.11.1/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/build-tools/35.0.1:$PATH
python3 -B tests/android_credentials/build.py
python3 -B tests/android_credentials/probe.py
(cd tests/wasm_core && cargo test --locked --features passkey)
```

两个脚本要 Python 3.11 以上。`probe.py` 只对 adb 里唯一的模拟器运行，会临时把系统的自动填充服务和凭据提供服务换成本实验，结束时换回；开始时会清掉提供方和实验浏览器的应用数据。安装包、动态库、合成库和临时钥匙都在被忽略的目录里，不提交。

## 来源怎么认

- 包名和签名证书由本服务向系统查询，不取被填充 App 给的任何字符串。
- 自动填充里，网页地址是被填充的 App 自己报的。只有“包名 + 证书”在构建时白名单里的浏览器才采信，并且只认 https；其他 App 报了也只按它自己的包名和证书匹配。
- 凭据管理器里，包名和签名由系统随请求给出；网页来源是调用方自己填的，填它所需的权限任何 App 都能拿到。白名单里的浏览器才采信（用 `androidx.credentials` 自带的白名单核对）；不在白名单却填了来源的调用方整个拒绝。
- 通行密钥只收白名单浏览器报的来源，普通 App 一律不给。请求里的 rpId 是网页写的：Rust 核心先确认它是来源主机名本身或父域，再交给 passkey-rs 按公共后缀表核对。
- 条目与 App 的绑定用实验字段 `KEEX_K007_ANDROID_CERT_SHA256`，不是字段契约；正式规则和 Digital Asset Links 归 K048。

## 第三方依赖

前三项只用于构建。进安装包的有 Kotlin 标准库、`androidx.credentials` 及其传递依赖（都不带原生库，也不申请权限），以及编进 `libkeex_wasm_core.so` 的 Rust 依赖。

| 名称 | 版本 | 许可证 | 来源 |
| --- | --- | --- | --- |
| Gradle | 8.11.1（发行包 SHA-256 `f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6`） | Apache-2.0 | services.gradle.org |
| Android Gradle 插件 | 8.7.3 | Apache-2.0 | Google Maven |
| Kotlin Gradle 插件与标准库 | 2.0.21 | Apache-2.0 | Maven Central |

| `androidx.credentials:credentials` | 1.3.0（传递依赖 `androidx.annotation` 1.5.0、`kotlinx-coroutines-core` 1.7.3） | Apache-2.0 | Google Maven、Maven Central |
| `passkey-authenticator`、`passkey-client`、`passkey-types` | 0.5.0（Cargo.toml 里写死，校验和在 `tests/wasm_core/Cargo.lock`） | MIT OR Apache-2.0 | crates.io，1Password/passkey-rs |

构建工具换掉只影响本目录的构建脚本。`androidx.credentials` 由 Android 团队维护，只在 `KeexCredentialService.kt`、`CredentialActivity.kt` 和测试登录页里用到；选 1.3.0 是因为 1.5.0 起它多带 `androidx.biometric` 等界面库。换掉它要自己按系统格式拼候选条目，Rust 核心和自动填充部分不受影响。

passkey-rs 只在 `tests/wasm_core` 的 `passkey` 特性里编译，WASM 和 NSH 主界面不带它。开这个特性后 Android 动态库多链接 83 个 crate（`p256`、`coset`、`ciborium`、`url`、`idna`、`public-suffix` 等），许可证都是 MIT、Apache-2.0、BSD、Zlib 或 Unicode-3.0；`passkey-client` 的联网部分（`reqwest`）是可选项，没有开。选 0.5.0 而不是 2026-10 才发的 0.6.0：后者刚把算法拆到新的 `passkey-crypto` 0.1，还没有使用记录。只用到它的认证器、请求解析和 rpId 核对，全部收在 `src/passkey.rs` 一个文件里；条目字段的读写是自己的，换库不影响已存的数据。已知的毛病见 K007 证据的问题 8、9，正式取舍归 K051。
