#!/usr/bin/env python3
"""K007 构建：Rust 核心编成 Android 动态库，生成合成库，再用 Gradle 出 debug 包（不是发行包）。

需要 ANDROID_HOME（含 NDK）、JDK 17、Gradle 8.11.1（PATH 里的 gradle）、rustup 的 Android 目标、
keepassxc-cli 和 ~/.android/debug.keystore。产物都在被忽略的目录里，不提交。
"""
import base64, hashlib, importlib.util, os, pathlib, platform, shutil, subprocess, sys
from xml.sax.saxutils import escape

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CORE = ROOT / "tests/wasm_core"
MAIN = HERE / "provider/src/main"
PASSWORD = "keex-k007-synthetic"  # 公开的合成主密码
ABIS = {"x86_64-linux-android": "x86_64", "aarch64-linux-android": "arm64-v8a"}
# (标题, 地址, 用户名, 密码, 是否绑定本机 debug 证书, 是否在回收站)；probe.py 按这些值核对
ENTRIES = [
    ("合成 App 登录", "androidapp://dev.keex.k007.client", "app-user", "app-synthetic-pw", True, False),
    ("合成网站登录", "https://login.example.com/", "web-user", "web-synthetic-pw", False, False),
    ("第二个网站账号", "https://login.example.com/path", "web-user-2", "web-synthetic-pw-2", False, False),
    ("回收站里的网站账号", "https://login.example.com/", "deleted-user", "deleted-pw", False, True),
]


def run(*command, **options):
    return subprocess.run([str(part) for part in command], check=True, **options)


def debug_certificate():
    """debug 签名证书的 SHA-256。provider 用它认实验浏览器，合成库用它绑定 App 条目。"""
    exported = run("keytool", "-exportcert", "-keystore", pathlib.Path.home() / ".android/debug.keystore",
                   "-storepass", "android", "-alias", "androiddebugkey", capture_output=True).stdout
    return hashlib.sha256(exported).hexdigest()


def native_libraries():
    spec = importlib.util.spec_from_file_location("core_build", CORE / "build.py")
    core_build = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(core_build)
    core_build.patched_source()
    sdk = pathlib.Path(os.environ["ANDROID_HOME"])
    ndk = sorted((sdk / "ndk").iterdir())[-1] / "toolchains/llvm/prebuilt" / f"{platform.system().lower()}-x86_64/bin"
    for triple, abi in ABIS.items():
        name = triple.upper().replace("-", "_")
        # 原生目标要接住 panic；16 KB 对齐给 Android 15 起的 16 KB 内存页设备。
        run("cargo", "build", "--release", "--locked", "--features", "passkey", "--target", triple, "--manifest-path", CORE / "Cargo.toml",
            "--target-dir", CORE / "target", env={
                **os.environ,
                "CARGO_PROFILE_RELEASE_PANIC": "unwind",
                f"CARGO_TARGET_{name}_LINKER": str(ndk / f"{triple}28-clang"),
                f"CARGO_TARGET_{name}_RUSTFLAGS": "-C link-arg=-Wl,-z,max-page-size=16384",
            })
        target = MAIN / "jniLibs" / abi
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy(CORE / "target" / triple / "release/libkeex_wasm_core.so", target)


def identifier(index):
    return base64.b64encode(bytes([index]) * 16).decode()


def entry(index, title, url, username, password, certificate):
    values = {"Title": title, "URL": url, "UserName": username, "Password": password}
    if certificate:
        values["KEEX_K007_ANDROID_CERT_SHA256"] = certificate
    strings = "".join(f"<String><Key>{key}</Key><Value>{escape(value)}</Value></String>" for key, value in values.items())
    return f"<Entry><UUID>{identifier(index)}</UUID>{strings}</Entry>"


def synthetic_vault(certificate):
    """合成库由 KeePassXC 写成 KDBX 4.1，不经过 keex 自己的 writer。"""
    kept, deleted = [], []
    for index, (title, url, username, password, bound, binned) in enumerate(ENTRIES, start=1):
        (deleted if binned else kept).append(entry(index, title, url, username, password, certificate if bound else None))
    xml = ("<?xml version=\"1.0\" encoding=\"utf-8\" standalone=\"yes\"?><KeePassFile><Meta><Generator>keex-k007</Generator>"
           f"<RecycleBinEnabled>True</RecycleBinEnabled><RecycleBinUUID>{identifier(201)}</RecycleBinUUID></Meta><Root>"
           f"<Group><UUID>{identifier(200)}</UUID><Name>K007</Name><Tags>k007</Tags>{''.join(kept)}"
           f"<Group><UUID>{identifier(201)}</UUID><Name>回收站</Name>{''.join(deleted)}</Group></Group></Root></KeePassFile>")
    build = HERE / "build"
    build.mkdir(exist_ok=True)
    (build / "k007.xml").write_text(xml, encoding="utf-8")
    vault = MAIN / "assets/k007.kdbx"
    vault.parent.mkdir(exist_ok=True)
    vault.unlink(missing_ok=True)
    run("keepassxc-cli", "import", "-q", "-p", build / "k007.xml", vault, input=f"{PASSWORD}\n{PASSWORD}\n", text=True)
    # 分组标签是 KDBX 4.1 才有的内容，KeePassXC 因此写成 4.1；没有它时 import 出来的是 3.1，核心只能读、不能保存。
    assert vault.read_bytes()[8:12] == bytes([1, 0, 4, 0]), "合成库不是 KDBX 4.1"


def main():
    certificate = debug_certificate()
    native_libraries()
    synthetic_vault(certificate)
    run("gradle", "--no-daemon", "-q", f"-PkeexTrustedBrowsers=dev.keex.k007.browser:{certificate}",
        ":provider:assembleDebug", ":client:assembleDebug", cwd=HERE)
    for apk in sorted(HERE.glob("*/build/outputs/apk/**/*.apk")):
        print(apk.relative_to(ROOT), apk.stat().st_size)


if __name__ == "__main__":
    sys.exit(main())
