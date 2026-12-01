"""宿主打包必须在构建或删除前拒绝重叠目录。"""
import json
import pathlib
import plistlib
import runpy
import shutil
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parent


class BuildReached(Exception):
    pass


class HostBuildTest(unittest.TestCase):
    def test_shared_cargo_target_uses_reported_executable(self):
        for host, platform in (("macos_host", "macos"), ("ios_host", "ios")):
            with self.subTest(host=host), tempfile.TemporaryDirectory() as temporary:
                parent = pathlib.Path(temporary)
                source = parent / "input.app"
                (source / "Contents/Resources/nsh").mkdir(parents=True)
                (source / "nsh").mkdir()
                (source / "Info.plist").write_bytes(plistlib.dumps({}))
                artifact = parent / "shared-target/selected-target/release" / f"keex-{platform}-host"
                artifact.parent.mkdir(parents=True)
                artifact.write_bytes(b"current executable")
                output = parent / "output.app"
                script = ROOT / host / "build.py"
                message = json.dumps({"reason": "compiler-artifact", "target": {"name": f"keex-{platform}-host"}, "executable": str(artifact)})
                original_copy = shutil.copy2
                def copy(actual, destination):
                    self.assertEqual(pathlib.Path(actual), artifact, "packager ignored Cargo executable path")
                    return original_copy(actual, destination)
                with patch("sys.argv", [str(script), str(source), str(output)]), \
                        patch.dict("os.environ", {"CARGO_TARGET_DIR": str(parent / "shared-target")}), \
                        patch("subprocess.run", return_value=SimpleNamespace(stdout=message)) as cargo, \
                        patch("shutil.copy2", side_effect=copy):
                    runpy.run_path(str(script), run_name="__main__")
                destination = output / ("Contents/MacOS/keex-host" if platform == "macos" else "keex-host")
                self.assertEqual(destination.read_bytes(), b"current executable")
                self.assertIn("--message-format=json-render-diagnostics", cargo.call_args_list[0].args[0])

    def test_empty_and_owned_output_can_be_replaced(self):
        for host, marker in (("macos_host", "macos"), ("ios_host", "ios")):
            for owned in (False, True):
                with self.subTest(host=host, owned=owned), tempfile.TemporaryDirectory() as temporary:
                    parent = pathlib.Path(temporary)
                    source = parent / "input.app"
                    source.mkdir()
                    output = parent / "output.app"
                    output.mkdir()
                    if owned:
                        (output / f".keex-{marker}-host").write_text(f"keex-{marker}-host-v1\n")
                    script = ROOT / host / "build.py"
                    with patch("sys.argv", [str(script), str(source), str(output)]), \
                            patch("subprocess.run", side_effect=BuildReached), \
                            self.assertRaises(BuildReached):
                        runpy.run_path(str(script), run_name="__main__")

    def test_unrelated_nonempty_output_preserves_sentinel(self):
        for host in ("macos_host", "ios_host"):
            with self.subTest(host=host), tempfile.TemporaryDirectory() as temporary:
                parent = pathlib.Path(temporary)
                source = parent / "input.app"
                source.mkdir()
                output = parent / "valuable"
                output.mkdir()
                sentinel = output / "sentinel.txt"
                sentinel.write_text("unrelated", encoding="utf-8")
                script = ROOT / host / "build.py"
                with patch("sys.argv", [str(script), str(source), str(output)]), \
                        patch("subprocess.run") as build, \
                        patch("shutil.copy2", side_effect=BuildReached):
                    try:
                        runpy.run_path(str(script), run_name="__main__")
                    except (SystemExit, BuildReached):
                        pass
                self.assertTrue(sentinel.exists(), "unrelated directory was deleted")
                build.assert_not_called()

    def test_disjoint_output_symlink_preserves_target(self):
        for host in ("macos_host", "ios_host"):
            with self.subTest(host=host), tempfile.TemporaryDirectory() as temporary:
                parent = pathlib.Path(temporary)
                source = parent / "input.app"
                source.mkdir()
                target = parent / "valuable.app"
                target.mkdir()
                sentinel = target / "sentinel.txt"
                sentinel.write_text("keep this file", encoding="utf-8")
                output = parent / "output.app"
                output.symlink_to(target, target_is_directory=True)
                script = ROOT / host / "build.py"
                with patch("sys.argv", [str(script), str(source), str(output)]), \
                        patch("subprocess.run") as build, \
                        patch("shutil.copy2", side_effect=BuildReached):
                    try:
                        runpy.run_path(str(script), run_name="__main__")
                    except (SystemExit, BuildReached):
                        pass
                self.assertTrue(sentinel.exists(), "output symlink target was deleted")
                self.assertEqual(sentinel.read_text(encoding="utf-8"), "keep this file")
                self.assertTrue(output.is_symlink())
                build.assert_not_called()

    def test_overlap_rejected_before_build_or_delete(self):
        with tempfile.TemporaryDirectory() as temporary:
            parent = pathlib.Path(temporary)
            source = parent / "input.app"
            source.mkdir()
            alias = parent / "alias.app"
            alias.symlink_to(source, target_is_directory=True)
            for host in ("macos_host", "ios_host"):
                script = ROOT / host / "build.py"
                for output in (source, parent, source / "child.app", alias, source / ".." / "input.app"):
                    with self.subTest(host=host, output=output), \
                            patch("sys.argv", [str(script), str(source), str(output)]), \
                            patch("subprocess.run", side_effect=BuildReached), \
                            patch("shutil.rmtree") as remove:
                        rejected = False
                        try:
                            runpy.run_path(str(script), run_name="__main__")
                        except SystemExit as error:
                            rejected = error.code != 0
                        except BuildReached:
                            pass
                        self.assertTrue(rejected, "overlapping output reached cargo build")
                        remove.assert_not_called()

    def test_disjoint_output_reaches_build(self):
        for host in ("macos_host", "ios_host"):
            script = ROOT / host / "build.py"
            with self.subTest(host=host), \
                    patch("sys.argv", [str(script), "/input.app", "/output.app"]), \
                    patch("subprocess.run", side_effect=BuildReached), \
                    self.assertRaises(BuildReached):
                runpy.run_path(str(script), run_name="__main__")


if __name__ == "__main__":
    unittest.main()
