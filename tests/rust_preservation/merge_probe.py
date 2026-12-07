"""隔离 _merge 保存重开诊断，不批准生产合并。

默认只开原版 `_merge`，`--eight-only` 保留八补丁缺陷对照；通过表示缺陷仍可复现。
`--preservation` 应用八补丁加 09-merge.patch：同样的输入必须得到完整的正确结果。"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
import shutil
import tarfile
import tempfile
import tomllib
import unittest
import xml.etree.ElementTree as ET
from dataclasses import replace
from collections import Counter

import build
import official_roundtrip
from kdbx_oracle import KdbxError, read_kdbx
from kdbx_oracle.semantic import canonicalize, diff
from matrix_checks import current_entries, fields, paths, uuid_hex

MERGE_PATCH = build.HERE / "patches/09-merge.patch"


def check_result(dest, source, actual, *, attachment, fixed):
    entries = current_entries(dest)
    if len(entries) != 1 or set(entries) != set(current_entries(source)) or set(entries) != set(current_entries(actual)):
        raise ValueError("expected one unchanged entry identity")
    identifier, = entries
    before, incoming = entries[identifier], current_entries(source)[identifier]
    if fields(before)["UserName"].value != "synthetic-official-base" or fields(incoming)["UserName"].value != "synthetic-source":
        raise ValueError("merge input controls missing")
    if before.findall("History/Entry") or incoming.findall("History/Entry"):
        raise ValueError("expected empty input histories")
    expected = replace(dest, root=copy.deepcopy(dest.root))
    entry = current_entries(expected)[identifier]
    next(s.find("Value") for s in entry.findall("String") if s.findtext("Key") == "UserName").text = "synthetic-source"
    entry.find("Times/LastModificationTime").text = incoming.findtext("Times/LastModificationTime")
    # 原版的“已知坏结果”：只有 UserName 与修改时间变了，旧值和附件都没带上
    changes = diff(canonicalize(expected), canonicalize(actual), ignore=())
    if changes and not fixed:
        raise ValueError("unexpected merge semantics: " + repr([c.label for c in changes]))
    if (dest.version, dest.cipher, dest.kdf, dest.compressed, dest.inner_stream) != (actual.version, actual.cipher, actual.kdf, actual.compressed, actual.inner_stream):
        raise ValueError("crypto configuration changed")
    pool = Counter(dest.binaries.values())
    history = entry.find("History")
    if history is None:
        history = ET.SubElement(entry, "History")
    snapshot = copy.deepcopy(before)
    for nested in snapshot.findall("History"):
        snapshot.remove(nested)
    history.append(snapshot)
    wanted = {"removed " + paths(dest)[identifier] + "/History"}
    if attachment:
        binary = next((b for b in incoming.findall("Binary") if b.findtext("Key") == "source-only.txt"), None)
        if binary is None or source.binaries[binary.find("Value").get("Ref")][0] != b"synthetic-source-attachment":
            raise ValueError("source attachment control missing")
        binary = copy.deepcopy(binary)
        original_ref = binary.find("Value").get("Ref")
        binary.find("Value").set("Ref", "merge-probe-source-only")
        expected = replace(expected, binaries={**dest.binaries, "merge-probe-source-only": source.binaries[original_ref]})
        entry.append(binary)
        wanted.add("removed " + paths(dest)[identifier] + "/Binary=source-only.txt")
        if fixed:
            pool[source.binaries[original_ref]] += 1
    if pool != Counter(actual.binaries.values()):
        raise ValueError("unexpected attachment pool semantics")
    gaps = {c.label for c in diff(canonicalize(expected), canonicalize(actual), ignore=())}
    if fixed:
        if gaps:
            raise ValueError("unexpected merge semantics: " + repr(sorted(gaps)))
        return ["no difference from the complete expected tree"]
    if gaps != wanted:
        raise ValueError("expected persistent defects not reproduced")
    return sorted(wanted)


def merge_view(decoded):
    """合并语义的投影：条目位置、各版本的用户名/修改时间/到期/附件内容/自定义图标，以及墓碑。

    官方 KeePass 保存时会补写缺省元素（图标编号、自动输入等），整树比较会被这些淹没。"""
    def version(entry):
        expires = (entry.findtext("Times/Expires") or "").lower() == "true"
        return (fields(entry)["UserName"].value, entry.findtext("Times/LastModificationTime"),
                entry.findtext("Times/ExpiryTime") if expires else None,
                sorted((b.findtext("Key"), decoded.binaries[b.find("Value").get("Ref")]) for b in entry.findall("Binary")),
                entry.findtext("CustomIconUUID"))
    locations = paths(decoded)
    entries = {identifier: (locations[identifier], version(entry), [version(v) for v in entry.findall("History/Entry")])
               for identifier, entry in current_entries(decoded).items()}
    deleted = sorted(uuid_hex(d.findtext("UUID")) for d in decoded.root.findall("Root/DeletedObjects/DeletedObject"))
    return entries, deleted


def official_sync(work, password, tools, mono_root):
    """同一对输入交给官方 KeePass 2.62 同步，与九补丁的合并结果比较。"""
    command, env = official_roundtrip.official_command(tools, mono_root)
    for merged in sorted(work.glob("*-merged.kdbx")):
        case = merged.name.removesuffix("-merged.kdbx")
        target = work / f"{case}-official.kdbx"
        shutil.copyfile(work / f"{case}-dest.kdbx", target)
        official_roundtrip.run([*command, "-c:Sync", str(target), "-pw:" + password,
                                "-File:" + str(work / f"{case}-source.kdbx")], env=env)
        unmerged, (ours, ours_deleted), (theirs, theirs_deleted) = (
            merge_view(read_kdbx(path.read_bytes(), password))
            for path in (work / f"{case}-dest.kdbx", merged, target))
        if unmerged == (theirs, theirs_deleted):
            raise ValueError(f"official sync changed nothing for {case}: the comparison proves nothing")
        note = "same"
        if case == "same-time":
            # 两边历史里同一时间的不同版本：官方只留一份，补丁两份都留
            (identifier, (location, current, versions)), = ours.items()
            extra = [v for v in versions if v not in theirs[identifier][2]]
            if len(extra) != 1:
                raise ValueError("expected exactly one extra same-time history version")
            ours = {identifier: (location, current, [v for v in versions if v not in extra])}
            note = "patch keeps one more same-time history version: " + extra[0][0]
        if (ours, ours_deleted) != (theirs, theirs_deleted):
            raise ValueError(f"official sync differs for {case}")
        print(f"official sync {case}: {note}")


def oracle_checks(work, password, fixed):
    cases = {}
    for kind in ("history", "attachment"):
        cases[kind] = [read_kdbx((work / f"{kind}-{stage}.kdbx").read_bytes(), password)
                       for stage in ("dest", "source", "merged", "reopened")]

    class PersistenceTests(unittest.TestCase):
        def test_saved_and_reopened_defects_with_full_semantics(self):
            for kind, (dest, source, merged, reopened) in cases.items():
                for actual in (merged, reopened):
                    gaps = check_result(dest, source, actual, attachment=kind == "attachment", fixed=fixed)
                    print(f"oracle {kind}: " + "; ".join(gaps))

        def test_reopened_copy_keeps_full_semantics(self):
            for merged in sorted(work.glob("*-merged.kdbx")):
                reopened = merged.with_name(merged.name.replace("-merged", "-reopened"))
                first, second = (canonicalize(read_kdbx(p.read_bytes(), password)) for p in (merged, reopened))
                self.assertEqual([c.label for c in diff(first, second, ignore=())], [], merged.name)

        def test_empty_result_rejected(self):
            dest, source, merged, _ = cases["history"]
            empty = replace(merged, root=copy.deepcopy(merged.root))
            group = empty.root.find("Root/Group")
            group.remove(group.find("Entry"))
            with self.assertRaises(ValueError):
                check_result(dest, source, empty, attachment=False, fixed=fixed)

        def test_unrelated_change_rejected(self):
            dest, source, merged, _ = cases["history"]
            changed = replace(merged, root=copy.deepcopy(merged.root))
            changed.root.find("Meta/DatabaseName").text = "synthetic-unexpected"
            with self.assertRaisesRegex(ValueError, "unexpected merge semantics"):
                check_result(dest, source, changed, attachment=False, fixed=fixed)

        def test_absent_source_attachment_rejected(self):
            dest, source, merged, _ = cases["attachment"]
            missing = replace(source, root=copy.deepcopy(source.root))
            entry = next(iter(current_entries(missing).values()))
            entry.remove(next(b for b in entry.findall("Binary") if b.findtext("Key") == "source-only.txt"))
            with self.assertRaisesRegex(ValueError, "source attachment control missing"):
                check_result(dest, missing, merged, attachment=True, fixed=fixed)

        def test_not_merged_is_not_a_pass(self):
            dest, source, _, _ = cases["history"]
            with self.assertRaises(ValueError):
                check_result(dest, source, dest, attachment=False, fixed=fixed)

        def test_other_mode_result_rejected(self):
            # 修复前后的结果互为对方的反例：同一份文件不能在两种判定下都通过
            for kind, (dest, source, merged, _) in cases.items():
                with self.assertRaises(ValueError):
                    check_result(dest, source, merged, attachment=kind == "attachment", fixed=not fixed)

        def test_wrong_password_rejected(self):
            with self.assertRaises(KdbxError):
                read_kdbx((work / "history-merged.kdbx").read_bytes(), "synthetic-wrong-password")

    result = unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(PersistenceTests))
    if not result.wasSuccessful():
        raise ValueError("persistent merge oracle checks failed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--preservation", action="store_true", help="应用八补丁与 09-merge.patch，并运行原保留 API 测试")
    modes.add_argument("--eight-only", action="store_true", help="保留八补丁加原版 _merge 的缺陷复现及原 API 测试")
    parser.add_argument("--official", nargs=2, type=build.Path, metavar=("TOOLS", "MONO_ROOT"),
                        help="再用官方 KeePass 2.62 同步同样的输入并比较（需 --preservation）")
    args = parser.parse_args()
    if args.official and not args.preservation:
        parser.error("--official requires --preservation")
    text = (build.REFERENCE / "Cargo.lock").read_text()
    archive = build.source_archive(tomllib.loads(text))
    parent = build.HERE / "target"
    parent.mkdir(exist_ok=True)
    manifest = json.loads((build.FIXTURES / "official_keepass_manifest.json").read_text())
    sample = manifest["samples"][0]
    data = (build.FIXTURES / sample["file"]).read_bytes()
    if hashlib.sha256(data).hexdigest() != sample["sha256"]:
        raise ValueError("registered official fixture digest mismatch")
    with tempfile.TemporaryDirectory(prefix="merge-", dir=parent) as name:
        work = build.Path(name)
        with tarfile.open(archive) as source:
            source.extractall(work, filter="data")
        if args.preservation or args.eight_only:
            upstream = work / ("keepass-" + build.VERSION)
            patches = (*build.PATCHES, MERGE_PATCH) if args.preservation else build.PATCHES
            for patch in patches:
                build.run(["git", "apply", "--directory=" + str(upstream.relative_to(build.ROOT)), str(patch)])
            data_dual, password_dual = build.make_case("dual-icons")
            (work / "dual-icons.kdbx").write_bytes(data_dual)
            (work / "dual-icons.password").write_text(password_dual)
            data_vault, password_vault = build.vault_fixture()
            (work / "vault.kdbx").write_bytes(data_vault)
            (work / "vault.password").write_text(password_vault)
            build.unknown_content_inputs(work)
            (work / "fixtures.tsv").write_text(build.registered_fixtures())
        package = (build.REFERENCE / "Cargo.toml").read_text().replace(
            'name = "keex-reference-writer"', f'name = "{build.NAME}"', 1
        ).replace('keepass = { ', f'keepass = {{ path = "keepass-{build.VERSION}", ', 1
        ).replace('["save_kdbx4"]', '["save_kdbx4", "_merge"]', 1)
        tests = ("merge_fixed", "preservation") if args.preservation else ("merge_probe",)
        package += '\n[features]\npreservation_probe = []\n'
        if args.eight_only:
            tests = ("merge_probe", "preservation")
        for test in tests:
            package += f'\n[[test]]\nname = "{test}"\npath = ' + json.dumps(str(build.HERE / f"tests/{test}.rs")) + "\n"
        (work / "Cargo.toml").write_text(package)
        (work / "Cargo.lock").write_text(build.isolated_lock(text))
        (work / "official.kdbx").write_bytes(data)
        (work / "password").write_text(manifest["password"])
        (work / "entry-id").write_text(manifest["entry"])
        arguments = ["cargo", "test", "--locked", "--offline", "--release",
                     "--manifest-path", str(work / "Cargo.toml"), "--target-dir",
                     str(parent / "merge-build")]
        for test in tests:
            arguments += ["--test", test]
        if args.eight_only:
            arguments += ["--features", "preservation_probe"]
        print(build.run(arguments + ["--", "--nocapture"], timeout=300))
        if (work / "Cargo.lock").read_text() != build.isolated_lock(text):
            raise ValueError("isolated lock changed")
        oracle_checks(work, manifest["password"], args.preservation)
        if args.official:
            official_sync(work, manifest["password"], *(path.resolve() for path in args.official))
    print("nine patches: merge results match the complete expected trees" if args.preservation
          else "upstream _merge: known defects reproduced")
    print("production merge/writer gate remains CLOSED")


if __name__ == "__main__":
    main()
