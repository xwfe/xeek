"""宿主打包必须在构建或删除前拒绝重叠目录。"""
import pathlib
import runpy
import tempfile
import unittest
from unittest.mock import patch

ROOT = pathlib.Path(__file__).resolve().parent


class BuildReached(Exception):
    pass


class HostBuildTest(unittest.TestCase):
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
