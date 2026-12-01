#!/usr/bin/env python3
"""构建 K092 Windows 实验宿主（未签名，不是发行包）。

用法：build.py <固定提交的 nsh.exe> <输出目录> [cargo 额外参数，如 --features trace]
先用 `nsh build --release` 把 SecurityApp.tsx 编成字节码，再把它编入宿主 exe。
输出目录放在仓库外；exe 运行时不读该目录里的任何文件。
"""
import os, pathlib, subprocess, sys

here = pathlib.Path(__file__).resolve().parent
nsh, output = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2]).resolve()
bundle = output / "bundle"
subprocess.run([str(nsh), "build", str(here.parent / "SecurityApp.tsx"), "-o", str(bundle), "--release"], check=True)
environment = dict(os.environ, KEEX_NSH_BUNDLE=str(bundle / "bundle.nshc"), CARGO_TARGET_DIR=str(output / "target"))
subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path", str(here / "Cargo.toml"), *sys.argv[3:]],
               check=True, env=environment)
print(output / "target" / "release" / "keex-nsh-windows-host.exe")
