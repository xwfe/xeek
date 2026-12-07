"""Add a public-API embedding host to a packaged synthetic NSH fixture."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import zipfile


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument("--apk", type=Path, required=True)
    parser.add_argument("--runtime", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    sdk = Path(os.environ["ANDROID_HOME"])
    build = sdk / "build-tools/35.0.1"
    android = sdk / "platforms/android-35/android.jar"
    source = Path(__file__).resolve().parent
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    for directory in ["classes", "dex"]:
        (out / directory).mkdir(exist_ok=True)

    def run(*command):
        subprocess.run([str(arg) for arg in command], check=True)

    run("javac", "--release", "17", "-encoding", "UTF-8", "-cp",
        os.pathsep.join(map(str, [android, args.runtime / "classes.jar"])),
        "-d", out / "classes", source / "IsolationActivity.java")
    run("jar", "cf", out / "host.jar", "-C", out / "classes", ".")
    run(build / "d8", "--min-api", "28", "--lib", android, "--output", out / "dex",
        args.runtime / "classes.jar", out / "host.jar")
    run(build / "aapt2", "link", "-I", android, "--manifest", source / "IsolationManifest.xml",
        "-o", out / "unsigned.apk")
    with zipfile.ZipFile(args.apk) as original, zipfile.ZipFile(
        out / "unsigned.apk", "a", compression=zipfile.ZIP_DEFLATED
    ) as target:
        for entry in original.infolist():
            if entry.filename in {"AndroidManifest.xml", "resources.arsc"}:
                continue
            if entry.filename.startswith(("META-INF/", "res/")):
                continue
            if re.fullmatch(r"classes\d*\.dex", entry.filename):
                continue
            target.writestr(entry.filename, original.read(entry))
        for dex in sorted((out / "dex").glob("*.dex")):
            target.write(dex, dex.name)
    run(build / "zipalign", "-f", "4", out / "unsigned.apk", out / "aligned.apk")
    run(build / "apksigner", "sign", "--ks", Path.home() / ".android/debug.keystore",
        "--ks-pass", "pass:android", "--key-pass", "pass:android", "--ks-key-alias", "androiddebugkey",
        "--out", out / "isolation.apk", out / "aligned.apk")
    print("ISOLATION_HOST_APK=" + str(out / "isolation.apk"))


if __name__ == "__main__":
    main()
