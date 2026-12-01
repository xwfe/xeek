"""重置的 Swift 源码契约；不代替 Apple 编译或跨进程运行。"""
import pathlib
import unittest


class ResetContractTest(unittest.TestCase):
    def test_reset_revokes_before_replacing_vault_and_keeps_epoch_file(self):
        source = (pathlib.Path(__file__).parent / "App/App.swift").read_text()
        reset = source.split("private func reset()", 1)[1].split("private func open(", 1)[0]
        self.assertNotIn('"epoch"', reset)
        self.assertIn("try Store.bumpEpoch()", reset)
        self.assertLess(reset.index("try Store.bumpEpoch()"), reset.index("removeItem"))
        self.assertLess(reset.index("try Store.bumpEpoch()"), reset.index("copyItem"))
        self.assertNotIn("try? Store.bumpEpoch()", reset)


if __name__ == "__main__":
    unittest.main()
