"""熄屏撤权的源码接线契约；不代替设备广播测试。"""
import pathlib
import unittest


class UnlockEpochContractTest(unittest.TestCase):
    def test_request_captures_epoch_before_worker_and_open_checks_it(self):
        root = pathlib.Path(__file__).parent / "provider/src/main/kotlin/dev/keex/k007"
        activity = (root / "UnlockActivity.kt").read_text()
        session = (root / "VaultSession.kt").read_text()
        self.assertIn("val generation = VaultSession.generation", activity)
        self.assertLess(activity.index("val generation = VaultSession.generation"), activity.index("thread {"))
        self.assertIn("VaultSession.unlock(applicationContext, typed, generation)", activity)
        self.assertIn("revocation.incrementAndGet()", session)
        self.assertIn("check(generation == expectedGeneration)", session)
        self.assertIn("if (generation != expectedGeneration)", session)
        self.assertLess(session.index("revocation.incrementAndGet()"), session.index("synchronized(this)"))


if __name__ == "__main__":
    unittest.main()
