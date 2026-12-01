"""K093：构建固定 K070 Worker 核心、NSH Web 包并组装同源资源。"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--nsh", type=Path, default=os.environ.get("NSH_CLI", Path.home() / "nsh-k090/target/debug/nsh"))
    parser.add_argument("--wasm-bindgen", type=Path, default=os.environ.get("NSH_WASM_BINDGEN", ROOT / "tests/wasm_core/.toolchain/tools/bin/wasm-bindgen"))
    args = parser.parse_args()
    nsh, bindgen = args.nsh.resolve(), args.wasm_bindgen.resolve()
    version = subprocess.check_output([str(bindgen), "--version"], text=True).strip()
    if version != "wasm-bindgen 0.2.129":
        raise RuntimeError("requires wasm-bindgen 0.2.129: " + version)
    spec = importlib.util.spec_from_file_location("k070_build", ROOT / "tests/wasm_core/build.py")
    core = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(core)
    # 复用校验归档、八补丁和 WASM 构建，不调用含 Darwin 工具链假定的 main。
    core.patched_source()
    core.WASM_BINDGEN = bindgen
    core.build_wasm(dict(os.environ))
    subprocess.run([str(nsh), "package", ".", "--target", "web"], cwd=HERE,
                   env={**os.environ, "NSH_WASM_BINDGEN": str(bindgen)}, check=True)
    name = json.loads((HERE / "nsh.json").read_text())["name"]
    out = HERE / ".nsh/out" / name
    if not (out / "index.html").is_file():
        raise RuntimeError("missing NSH output: " + str(out))
    (out / "wasm").mkdir(exist_ok=True)
    sources = {"kdbx-worker.js": ROOT / "tests/web_storage/site/kdbx-worker.js"}
    for filename in ("keex_wasm_core.js", "keex_wasm_core_bg.wasm"):
        sources["wasm/" + filename] = core.SITE_OUT / filename
    hashes = {}
    for relative, source in sources.items():
        shutil.copyfile(source, out / relative)
        hashes[relative] = hashlib.sha256((out / relative).read_bytes()).hexdigest()
    (out / "worker-assets.json").write_text(json.dumps(hashes, indent=2) + "\n")
    print("assembled " + str(out), flush=True)
    print(json.dumps(hashes, sort_keys=True), flush=True)


if __name__ == "__main__":
    main()
