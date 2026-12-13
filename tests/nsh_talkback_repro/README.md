# K107：单输入框 TalkBack 复现

只用公开合成文本，无密码库、自定义 Rust 或网络能力。`App.tsx` 对应 [K107 §2](../../adr/evidence/K107_ANDROID_TALKBACK.md#2-单输入框最小复现)；[§6](../../adr/evidence/K107_ANDROID_TALKBACK.md#6-2026-12-07独立最小示例实测) 记录独立打包、空值/有值的双停靠、编辑动作、语音和证据哈希。不是修复，也不批准生产使用。

在仓库根执行，使用已有 SDK/NDK、唯一 `keex35` 与固定 NSH v0.6.1 `2f51d8611677c8a6bbad937b39756e8d0cc45350`：

```sh
. ~/android-env.sh
CARGO_PROFILE_DEV_DEBUG=0 "$HOME/nsh-k090/target/debug/nsh" package tests/nsh_talkback_repro --target android --abi x86_64 --run
```

包 ID 为 `dev.keex.talkbackrepro`，不覆盖现有实验；默认仅调试密钥签名。生成的 `.nsh` 与 APK 不提交。启用镜像自带 TalkBack，确认 `FEEDBACK_SPOKEN` 已绑定；保持字号 1.0、默认语音设置。按 K107 的硬件手势路线检查两向焦点和实际语音，边界提示音不计新停靠。空值后双击编辑输入 `synthetic-user`，再清空；隐藏键盘并确认前台包后再检查焦点。完成手势后才导出树，避免 UIAutomator 干扰读屏服务。

本次未运行 Android 自动测试；后续若运行 `nsh test --target android`，也须设置 `CARGO_PROFILE_DEV_DEBUG=0`。masked、真实中文组字、Tab、动态名称和修复前后对照不在本次已验范围。

## 名称站隔离与同宿主原生基线

[Isolation.tsx](Isolation.tsx) 用公开 `host.params.variant` 选择 `original`、`no-label`、`hint-label`、`external-text`、`bounded`、`root-no`、`root-yes`、`input-no`、`input-yes`、`native`。`root-*` 指 TSX Box，不是 NshView。额外的 `host-no-focus` / `host-no-a11y` 由 [app 自有 Activity](IsolationActivity.java) 在实际 NshView 上调用继承的公开 Android View 方法，非修改 NSH；默认打包的 AppActivity 没有这些 intent 开关。没有借反射或内部 API 切换根。

原生基线需要 embedding host 注册 `keex.repro.editor`；普通 AppActivity 不能仅靠运行本 TSX 自动注册。下面复用现有固定 runtime Java/classes.jar 与 APK 中的资产/native 库，用 [manifest](IsolationManifest.xml) 和 [构建脚本](build_isolation.py) 生成独立宿主。不构建或替换 NSH 源码，不新增工具；仅使用已有 JDK 17、SDK/build-tools 35.0.1 和 debug keystore。build_isolation.py 只用于本合成 APK，不是通用资源合并器或发行打包方案。

在仓库根执行：

```sh
. ~/android-env.sh
OUT="$HOME/k090-logs/k107-isolation-rerun"
mkdir -p "$OUT/staging"
CARGO_PROFILE_DEV_DEBUG=0 "$HOME/nsh-k090/target/debug/nsh" package tests/nsh_talkback_repro/Isolation.tsx --target android --abi x86_64 --name 'K107 对照' --id dev.keex.talkbackisolate --out "$OUT/staging"
python3.12 -B tests/nsh_talkback_repro/build_isolation.py --apk "$OUT/staging/K107 对照.apk" --runtime "$HOME/nsh-k090/target/android/debug" --out "$OUT/host"
adb -s emulator-5554 install -r "$OUT/host/isolation.apk"
adb -s emulator-5554 shell am start -n dev.keex.talkbackisolate/.IsolationActivity --es variant original
```

每次变体前 force-stop 此独立包再用同一 am start 命令传入 variant；不要改 NSH 或现有实验。确认 TalkBack bound/touch exploration，键盘隐藏，前台为此包；硬件右划 4、左划 4，每步截图和等待 TTS 完成，之后才导出树。`host-no-focus` 初始会打开 IME，核对可见后只返回一次隐藏，不能额外返回退出示例。`K107_TREE` 的 JSON 提供 native class、无障碍 class、bounds、description/text、重要性 mode/bool、读屏和键盘焦点属性；与焦点日志、XML 互证。完整结果、各站朗读及 204 项证据清单见 [K107 §7](../../adr/evidence/K107_ANDROID_TALKBACK.md#7-2026-12-07名称站隔离变体)。

本轮对 hint-label/native 另做有值遍历：硬件触摸探索编辑框、在框外双击激活 IME，输入合成 `synthetic-user`，确认 IME 隐藏与前台后双向各划两次。名称作为 hint 的单站不能证明独立 label+placeholder API 已修复；无 label/隐藏 wrapper 导致的名称丢失也不算修复。所有原始输出仅存仓库外，不提交 APK、录屏、截图、日志或 TalkBack 偏好。
