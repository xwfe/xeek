#!/usr/bin/env python3
"""把 `nsh package --target macos` 产物里的界面资源装进 keex 的 macOS 实验宿主（ad hoc 签名，不是发行包）。

用法：build.py <nsh 产出的 .app> <输出 .app> [both|js|direct]
第三个参数选撤权通路：both（默认）原生通知里先直调 Rust 再发 keex.revoke；js 只发 keex.revoke；direct 只直调 Rust。
"""
import json, pathlib, plistlib, shutil, subprocess, sys

here = pathlib.Path(__file__).resolve().parent
source, output = (pathlib.Path(path) for path in sys.argv[1:3])
if output.is_symlink():
    raise SystemExit("输出目录不能是符号链接")
source, output = source.resolve(), output.resolve()
if source == output or source in output.parents or output in source.parents:
    raise SystemExit("输入和输出目录不能重叠")
marker = output / ".keex-macos-host"
if output.exists() and (not output.is_dir() or (any(output.iterdir()) and (
        output.suffix != ".app" or marker.is_symlink() or not marker.is_file()
        or marker.read_text(encoding="utf-8") != "keex-macos-host-v1\n"))):
    raise SystemExit("非空输出目录不是本脚本产出的应用包")
mode = sys.argv[3] if len(sys.argv) > 3 else "both"
features = {"both": "js-revoke,direct-revoke", "js": "js-revoke", "direct": "direct-revoke"}[mode]

build = subprocess.run(["cargo", "build", "--release", "--locked", "--no-default-features", "--features", features,
                "--message-format=json-render-diagnostics", "--manifest-path", str(here / "Cargo.toml")],
                check=True, stdout=subprocess.PIPE, text=True)
executables = [pathlib.Path(message["executable"]) for line in build.stdout.splitlines()
               if (message := json.loads(line)).get("reason") == "compiler-artifact"
               and message.get("target", {}).get("name") == "keex-macos-host" and message.get("executable")]
if len(executables) != 1:
    raise SystemExit("构建未返回唯一的宿主可执行文件")
if output.exists():
    shutil.rmtree(output)
contents = output / "Contents"
(contents / "MacOS").mkdir(parents=True)
shutil.copy2(executables[0], contents / "MacOS/keex-host")
shutil.copytree(source / "Contents/Resources/nsh", contents / "Resources/nsh")
with open(contents / "Info.plist", "wb") as file:
    plistlib.dump({
        "CFBundleDevelopmentRegion": "zh-Hans",
        "CFBundleExecutable": "keex-host",
        "CFBundleIdentifier": "dev.keex.nshcandidate.host",
        "CFBundleName": "keex 宿主实验",
        "CFBundleDisplayName": "keex 宿主实验",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": "0.0.1",
        "CFBundleVersion": "1",
        "LSMinimumSystemVersion": "14.0",
        "NSHighResolutionCapable": True,
        "NSPrincipalClass": "NSApplication",
    }, file)
marker.write_text("keex-macos-host-v1\n", encoding="utf-8")
subprocess.run(["codesign", "--force", "--sign", "-", str(output)], check=True)
