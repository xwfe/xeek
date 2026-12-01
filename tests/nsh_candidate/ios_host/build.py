#!/usr/bin/env python3
"""把 `nsh package --target ios-simulator` 产物里的界面资源装进 keex 的 iOS 实验宿主（模拟器，ad hoc 签名，不是发行包）。

用法：build.py <nsh 产出的 .app> <输出 .app>
"""
import json, os, pathlib, plistlib, shutil, subprocess, sys

here = pathlib.Path(__file__).resolve().parent
source, output = (pathlib.Path(path) for path in sys.argv[1:3])
if output.is_symlink():
    raise SystemExit("输出目录不能是符号链接")
source, output = source.resolve(), output.resolve()
if source == output or source in output.parents or output in source.parents:
    raise SystemExit("输入和输出目录不能重叠")
marker = output / ".keex-ios-host"
if output.exists() and (not output.is_dir() or (any(output.iterdir()) and (
        output.suffix != ".app" or marker.is_symlink() or not marker.is_file()
        or marker.read_text(encoding="utf-8") != "keex-ios-host-v1\n"))):
    raise SystemExit("非空输出目录不是本脚本产出的应用包")
target = "aarch64-apple-ios-sim"

build = subprocess.run(["cargo", "build", "--release", "--locked", "--target", target,
                "--message-format=json-render-diagnostics",
                "--manifest-path", str(here / "Cargo.toml")],
               check=True, stdout=subprocess.PIPE, text=True,
               env={**os.environ, "IPHONEOS_DEPLOYMENT_TARGET": "15.0"})
executables = [pathlib.Path(message["executable"]) for line in build.stdout.splitlines()
               if (message := json.loads(line)).get("reason") == "compiler-artifact"
               and message.get("target", {}).get("name") == "keex-ios-host" and message.get("executable")]
if len(executables) != 1:
    raise SystemExit("构建未返回唯一的宿主可执行文件")
if output.exists():
    shutil.rmtree(output)
output.mkdir(parents=True)
shutil.copy2(executables[0], output / "keex-host")
shutil.copytree(source / "nsh", output / "nsh")
with open(source / "Info.plist", "rb") as file:
    info = plistlib.load(file)
info.update({
    "CFBundleDevelopmentRegion": "zh-Hans",
    "CFBundleExecutable": "keex-host",
    "CFBundleIdentifier": "dev.keex.nshcandidate.host",
    "CFBundleName": "keex 宿主实验",
    "CFBundleDisplayName": "keex 宿主实验",
})
with open(output / "Info.plist", "wb") as file:
    plistlib.dump(info, file)
marker.write_text("keex-ios-host-v1\n", encoding="utf-8")
subprocess.run(["codesign", "--force", "--sign", "-", "--timestamp=none", str(output)], check=True)
