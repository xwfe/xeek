#!/usr/bin/env python3
"""K008 构建：Rust 核心编成 iOS 模拟器静态库，生成合成库，再用 swiftc 出主程序和凭据扩展（ad hoc 签名，不是发行包）。

需要 Xcode（iOS 模拟器 SDK）、rustup 的 aarch64-apple-ios-sim 目标和 keepassxc-cli（PATH 里或 KEEPASSXC_CLI 指向）。
产物都在被忽略的 build/ 里，不提交。
"""
import argparse, base64, importlib.util, os, pathlib, plistlib, shutil, subprocess, sys, uuid
from xml.sax.saxutils import escape

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CORE = ROOT / "tests/wasm_core"
BUILD = HERE / "build"
TRIPLE = "aarch64-apple-ios-sim"
TARGET = "arm64-apple-ios17.0-simulator"
SYNTHETIC_PHRASE = "keex-k008-synthetic"  # 公开的合成主密码
HOST = "login.k008.localhost"
# (标题, 地址, 用户名, 条目密码, 是否在回收站)；site.py 和探针按这些值核对
ENTRIES = [
    ("合成网站登录", f"https://{HOST}/", "web-user", "web-synthetic-pw", False),
    ("第二个网站账号", f"https://{HOST}/path", "web-user-2", "web-synthetic-pw-2", False),
    ("回收站里的网站账号", f"https://{HOST}/", "deleted-user", "deleted-pw", True),
    ("空密码账号", f"https://{HOST}/", "empty-user", "", False),
    ("http 账号", f"http://{HOST}/", "http-user", "http-synthetic-pw", False),
    ("别的网站", "https://other.localhost/", "other-user", "other-synthetic-pw", False),
]
# 反例：登记进系统索引、但库里给不出的身份（回收站、空密码、别的网站的条目、不存在的条目）。
STALE = [("deleted-user", 3), ("empty-user", 4), ("other-user", 6), ("ghost-user", 99)]
ENTITLEMENTS = {
    "com.apple.developer.authentication-services.autofill-credential-provider": True,
    "com.apple.security.application-groups": ["group.dev.keex.k008"],
    "keychain-access-groups": ["dev.keex.k008.shared"],
}


def run(*command, **options):
    return subprocess.run([str(part) for part in command], check=True, **options)


def output(*command):
    return run(*command, capture_output=True, text=True).stdout.strip()


def static_library():
    spec = importlib.util.spec_from_file_location("core_build", CORE / "build.py")
    core_build = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(core_build)
    core_build.patched_source()
    # 原生目标要接住 panic，所以不用 abort。
    run("cargo", "build", "--release", "--locked", "--features", "passkey", "--target", TRIPLE, "--manifest-path", CORE / "Cargo.toml",
        "--target-dir", CORE / "target", env={**os.environ, "CARGO_PROFILE_RELEASE_PANIC": "unwind", "IPHONEOS_DEPLOYMENT_TARGET": "17.0"})
    return CORE / "target" / TRIPLE / "release/libkeex_wasm_core.a"


def identifier(index):
    return bytes([index]) * 16


def entry(index, title, url, username, secret):
    values = {"Title": title, "URL": url, "UserName": username, "Password": secret}
    strings = "".join(f"<String><Key>{key}</Key><Value>{escape(value)}</Value></String>" for key, value in values.items())
    return f"<Entry><UUID>{base64.b64encode(identifier(index)).decode()}</UUID>{strings}</Entry>"


def synthetic_vault(target):
    """合成库由 KeePassXC 写成 KDBX 4.1，不经过 keex 自己的 writer。"""
    kept, deleted = [], []
    for index, (title, url, username, secret, binned) in enumerate(ENTRIES, start=1):
        (deleted if binned else kept).append(entry(index, title, url, username, secret))
    group, bin_ = (base64.b64encode(identifier(index)).decode() for index in (200, 201))
    xml = ("<?xml version=\"1.0\" encoding=\"utf-8\" standalone=\"yes\"?><KeePassFile><Meta><Generator>keex-k008</Generator>"
           f"<RecycleBinEnabled>True</RecycleBinEnabled><RecycleBinUUID>{bin_}</RecycleBinUUID></Meta><Root>"
           f"<Group><UUID>{group}</UUID><Name>K008</Name><Tags>k008</Tags>{''.join(kept)}"
           f"<Group><UUID>{bin_}</UUID><Name>回收站</Name>{''.join(deleted)}</Group></Group></Root></KeePassFile>")
    (BUILD / "k008.xml").write_text(xml, encoding="utf-8")
    target.unlink(missing_ok=True)
    cli = os.environ.get("KEEPASSXC_CLI", "keepassxc-cli")
    run(cli, "import", "-q", "-p", BUILD / "k008.xml", target, input=f"{SYNTHETIC_PHRASE}\n{SYNTHETIC_PHRASE}\n", text=True)
    # 分组标签是 KDBX 4.1 才有的内容，KeePassXC 因此写成 4.1；没有它时 import 出来的是 3.1，核心只能读、不能保存。
    assert target.read_bytes()[8:12] == bytes([1, 0, 4, 0]), "合成库不是 KDBX 4.1"


def generated_swift():
    rows = ", ".join(f'("{HOST}", "{user}", "{uuid.UUID(bytes=identifier(index))}")' for user, index in STALE)
    path = BUILD / "Generated.swift"
    path.write_text(f"// build.py 生成\nenum StaleIdentities {{ static let all: [(String, String, String)] = [{rows}] }}\n", encoding="utf-8")
    return path


def entitlements(bundle_id, dropped):
    """模拟器上没有开发团队，所以标识符前面没有团队前缀。真机和发行签名要换成带前缀的写法。"""
    values = {"application-identifier": bundle_id, **{key: value for key, value in ENTITLEMENTS.items() if not any(word in key for word in dropped)}}
    path = BUILD / f"{bundle_id}.xcent"
    path.write_bytes(plistlib.dumps(values))
    return path


def compile_bundle(bundle, name, sources, library, sdk, mode, dropped, extension):
    bundle.mkdir(parents=True)
    info = plistlib.loads((HERE / ("Extension" if extension else "App") / "Info.plist").read_bytes())
    (bundle / "Info.plist").write_bytes(plistlib.dumps(info, fmt=plistlib.FMT_BINARY))
    xcent = entitlements(info["CFBundleIdentifier"], dropped)
    flags = []
    if mode in ("both", "section"):
        # Xcode 给模拟器包的做法：entitlement 放进 Mach-O 的 __TEXT,__entitlements 段。
        flags = ["-Xlinker", "-sectcreate", "-Xlinker", "__TEXT", "-Xlinker", "__entitlements", "-Xlinker", xcent]
    if extension:
        flags += ["-application-extension", "-Xlinker", "-e", "-Xlinker", "_NSExtensionMain"]
    run("xcrun", "--sdk", "iphonesimulator", "swiftc", "-sdk", sdk, "-target", TARGET, "-O", "-parse-as-library", "-module-name", name,
        "-I", ROOT / "tests/mobile/ios/include", *sources, library, "-framework", "CoreFoundation", "-framework", "Security",
        "-Xlinker", "-dead_strip", *flags, "-o", bundle / name)
    return xcent


def sign(bundle, xcent, mode):
    extra = ["--entitlements", xcent] if mode in ("both", "codesign") else []
    run("codesign", "--force", "--sign", "-", "--timestamp=none", *extra, bundle)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--entitlements", choices=["both", "section", "codesign", "none"], default="section", help="entitlement 放在哪：链接段、codesign、两处都放或都不放")
    parser.add_argument("--drop", nargs="*", default=[], help="去掉名字里含这些词的 entitlement，例如 autofill application-groups keychain")
    parser.add_argument("--skip-core", action="store_true", help="不重编 Rust 静态库")
    options = parser.parse_args()
    library = CORE / "target" / TRIPLE / "release/libkeex_wasm_core.a" if options.skip_core else static_library()
    shutil.rmtree(BUILD / "KeexK008.app", ignore_errors=True)
    BUILD.mkdir(exist_ok=True)
    sdk = output("xcrun", "--sdk", "iphonesimulator", "--show-sdk-path")
    app = BUILD / "KeexK008.app"
    appex = app / "PlugIns/KeexK008Provider.appex"
    shared = [HERE / "Shared/Core.swift"]
    app_xcent = compile_bundle(app, "KeexK008", [*shared, generated_swift(), HERE / "App/App.swift"], library, sdk, options.entitlements, options.drop, False)
    appex_xcent = compile_bundle(appex, "KeexK008Provider", [*shared, HERE / "Extension/Provider.swift"], library, sdk, options.entitlements, options.drop, True)
    synthetic_vault(app / "k008.kdbx")
    sign(appex, appex_xcent, options.entitlements)
    sign(app, app_xcent, options.entitlements)
    for binary in (app / "KeexK008", appex / "KeexK008Provider"):
        print(binary.relative_to(ROOT), binary.stat().st_size)
    print("entitlements:", options.entitlements, "dropped:", options.drop)


if __name__ == "__main__":
    sys.exit(main())
