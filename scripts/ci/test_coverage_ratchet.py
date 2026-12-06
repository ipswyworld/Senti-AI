"""Tests for coverage_ratchet.py. Run: python -m unittest discover -s scripts/ci -p "test_*.py" -v"""
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coverage_ratchet as cr  # noqa: E402


class Ratchet(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.floor = self.tmp / "floor.txt"

    def _floor(self, text):
        self.floor.write_text(text)

    def _cov(self, pct):
        p = self.tmp / "cov.json"
        p.write_text(json.dumps({"data": [{"totals": {"lines": {"percent": pct}}}]}))
        return p

    def test_checked_in_floor_parses_to_a_percentage(self):
        # Was pinned to the 0.0 placeholder; the floor has since been raised to a measured value.
        self.assertTrue(0.0 <= cr.read_floor() <= 100.0)

    def test_read_floor_ignores_comments(self):
        self._floor("# c\n41.5  # trailing\n")
        self.assertEqual(cr.read_floor(self.floor), 41.5)

    def test_bad_floor_files(self):
        for text in ("", "# only comment\n", "1\n2\n", "abc\n", "101\n", "-1\n"):
            self._floor(text)
            with self.assertRaises(ValueError, msg=text):
                cr.read_floor(self.floor)

    def test_check_pass_fail_boundary(self):
        self._floor("50\n")
        f = str(self.floor)
        self.assertEqual(cr.main(["check", "--measured", "50", "--floor-file", f]), 0)
        self.assertEqual(cr.main(["check", "--measured", "72.3", "--floor-file", f]), 0)
        self.assertEqual(cr.main(["check", "--measured", "49.99", "--floor-file", f]), 1)

    def test_floor_zero_never_fails(self):
        self._floor("0\n")
        self.assertEqual(cr.main(["check", "--measured", "0", "--floor-file", str(self.floor)]), 0)

    def test_reads_llvm_cov_json(self):
        self._floor("40\n")
        self.assertEqual(cr.main(["check", "--llvm-cov-json", str(self._cov(39.0)), "--floor-file", str(self.floor)]), 1)
        self.assertEqual(cr.main(["check", "--llvm-cov-json", str(self._cov(41.0)), "--floor-file", str(self.floor)]), 0)

    def test_malformed_json_is_error_not_pass(self):
        self._floor("0\n")
        bad = self.tmp / "bad.json"
        bad.write_text("{}")
        self.assertEqual(cr.main(["check", "--llvm-cov-json", str(bad), "--floor-file", str(self.floor)]), 2)
        self.assertEqual(cr.main(["check", "--llvm-cov-json", str(self.tmp / "nope.json"), "--floor-file", str(self.floor)]), 2)

    def test_next_floor_never_decreases_and_applies_slack(self):
        self.assertEqual(cr.next_floor(0, 55.37), 54.3)
        self.assertEqual(cr.next_floor(60, 55.37), 60)
        self.assertEqual(cr.next_floor(0, 0.4), 0)

    def test_ratchet_write_keeps_comments_and_updates_number(self):
        self._floor("# keep me\n0\n")
        self.assertEqual(cr.main(["ratchet", "--measured", "33.33", "--floor-file", str(self.floor), "--write"]), 0)
        self.assertEqual(self.floor.read_text().splitlines(), ["# keep me", "32.3"])
        self.assertEqual(cr.read_floor(self.floor), 32.3)

    def test_ratchet_without_write_does_not_touch_file(self):
        self._floor("0\n")
        cr.main(["ratchet", "--measured", "80", "--floor-file", str(self.floor)])
        self.assertEqual(self.floor.read_text(), "0\n")


if __name__ == "__main__":
    unittest.main()
