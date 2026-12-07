# K107：单输入框 TalkBack 复现

只用公开合成文本，无密码库、自定义 Rust 或网络能力。`App.tsx` 对应 [K107 §2](../../adr/evidence/K107_ANDROID_TALKBACK.md#2-单输入框最小复现)；[§6](../../adr/evidence/K107_ANDROID_TALKBACK.md#6-2026-12-07独立最小示例实测) 记录独立打包、空值/有值的双停靠、编辑动作、语音和证据哈希。不是修复，也不批准生产使用。

在仓库根执行，使用已有 SDK/NDK、唯一 `keex35` 与固定 NSH v0.6.1 `2f51d8611677c8a6bbad937b39756e8d0cc45350`：

```sh
. ~/android-env.sh
CARGO_PROFILE_DEV_DEBUG=0 "$HOME/nsh-k090/target/debug/nsh" package tests/nsh_talkback_repro --target android --abi x86_64 --run
```

包 ID 为 `dev.keex.talkbackrepro`，不覆盖现有实验；默认仅调试密钥签名。生成的 `.nsh` 与 APK 不提交。启用镜像自带 TalkBack，确认 `FEEDBACK_SPOKEN` 已绑定；保持字号 1.0、默认语音设置。按 K107 的硬件手势路线检查两向焦点和实际语音，边界提示音不计新停靠。空值后双击编辑输入 `synthetic-user`，再清空；隐藏键盘并确认前台包后再检查焦点。完成手势后才导出树，避免 UIAutomator 干扰读屏服务。

本次未运行 Android 自动测试；后续若运行 `nsh test --target android`，也须设置 `CARGO_PROFILE_DEV_DEBUG=0`。masked、真实中文组字、Tab、动态名称和修复前后对照不在本次已验范围。
