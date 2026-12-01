"""重置的 Swift 源码契约；不代替 Apple 编译或跨进程运行。"""
import pathlib
import itertools
import unittest


class ResetContractTest(unittest.TestCase):
    def test_reset_revokes_after_replacing_vault_and_keeps_epoch_file(self):
        source = (pathlib.Path(__file__).parent / "App/App.swift").read_text()
        reset = source.split("private func reset()", 1)[1].split("private func open(", 1)[0]
        self.assertNotIn('"epoch"', reset)
        self.assertIn("try Store.bumpEpoch()", reset)
        self.assertEqual(reset.count("try Store.bumpEpoch()"), 1)
        self.assertLess(reset.index("copyItem"), reset.index("try Store.bumpEpoch()"))
        self.assertNotIn("try? Store.bumpEpoch()", reset)

    def test_interleaved_unlock_cannot_cache_old_vault_with_final_epoch(self):
        source = (pathlib.Path(__file__).parent / "App/App.swift").read_text()
        reset = source.split("private func reset()", 1)[1].split("private func open(", 1)[0]
        reset_order = sorted(("replace", "bump"), key=lambda step: reset.index(
            "copyItem" if step == "replace" else "try Store.bumpEpoch()"))
        for steps in itertools.permutations(("replace", "bump", "start", "read", "cache")):
            if [s for s in steps if s in reset_order] != reset_order:
                continue
            if [s for s in steps if s in ("start", "read", "cache")] != ["start", "read", "cache"]:
                continue
            epoch, vault = 0, "old"
            for step in steps:
                if step == "replace": vault = "new"
                elif step == "bump": epoch += 1
                elif step == "start": started = epoch
                elif step == "read": opened = vault
                else: cached = (opened, started)
            self.assertNotEqual(cached, ("old", epoch), steps)


if __name__ == "__main__":
    unittest.main()
