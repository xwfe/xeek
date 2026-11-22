# K007：Android 系统自动填充合成实验

Kotlin 的 `AutofillService` 直接经 JNI 调共享 Rust 核心（`tests/wasm_core`），不加载 NSH、QuickJS 或 Flutter。只用合成库和 debug 签名包，不是生产提供者。结果与限制见 [K007 证据](../../adr/evidence/K007.md)。

| 目录 | 内容 |
| --- | --- |
| `provider/` | 填充服务：识别登录框、核对来源、锁库时只给解锁入口、选中后才取密码 |
| `client/` | 被填充的登录页，一份代码出三个包：普通 App、白名单里的实验浏览器、没有任何条目的包 |
| `build.py` | 编 Rust 动态库、用 KeePassXC 生成合成库、出四个 debug 包 |
| `probe.py` | 装进模拟器，经系统自动填充界面逐项核对 |

## 运行

需要 JDK 17、Gradle 8.11.1、Android SDK（平台 35、Build Tools 35.0.1、NDK）、rustup 的 `x86_64-linux-android` 和 `aarch64-linux-android` 目标、`keepassxc-cli` 2.7.12、`~/.android/debug.keystore`，以及一台已启动的模拟器。

```sh
export ANDROID_HOME=~/Android/Sdk
export PATH=~/.local/gradle/gradle-8.11.1/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/build-tools/35.0.1:$PATH
python3 -B tests/android_credentials/build.py
python3 -B tests/android_credentials/probe.py
(cd tests/wasm_core && cargo test --locked)
```

`probe.py` 只对 adb 里唯一的模拟器运行，会临时把系统自动填充服务换成本实验，结束时换回。安装包、动态库、合成库和临时钥匙都在被忽略的目录里，不提交。

## 来源怎么认

- 包名和签名证书由本服务向系统查询，不取被填充 App 给的任何字符串。
- 网页地址是被填充的 App 自己报的。只有“包名 + 证书”在构建时白名单里的浏览器才采信，并且只认 https；其他 App 报了也只按它自己的包名和证书匹配。
- 条目与 App 的绑定用实验字段 `KEEX_K007_ANDROID_CERT_SHA256`，不是字段契约；正式规则和 Digital Asset Links 归 K048。

## 第三方构建工具

都只用于构建，包内运行时依赖只有 Kotlin 标准库。

| 名称 | 版本 | 许可证 | 来源 |
| --- | --- | --- | --- |
| Gradle | 8.11.1（发行包 SHA-256 `f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6`） | Apache-2.0 | services.gradle.org |
| Android Gradle 插件 | 8.7.3 | Apache-2.0 | Google Maven |
| Kotlin Gradle 插件与标准库 | 2.0.21 | Apache-2.0 | Maven Central |

换掉它们只影响本目录的构建脚本，不影响 Rust 核心和 Kotlin 源码。
