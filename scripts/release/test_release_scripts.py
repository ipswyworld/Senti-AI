"""Unit tests for scripts/release. Run: python -m unittest discover -s scripts/release -v"""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import changelog as cl  # noqa: E402
import verify_version as vv  # noqa: E402


class PreviousTag(unittest.TestCase):
    def test_first_release_has_no_previous(self):
        self.assertIsNone(cl.previous_tag("v1.0.0", []))
        self.assertIsNone(cl.previous_tag("v1.0.0", ["v1.0.0"]))

    def test_picks_highest_lower_by_semver_not_lexically(self):
        tags = ["v1.2.0", "v1.10.0", "v1.9.9", "v2.0.0"]
        self.assertEqual(cl.previous_tag("v2.0.0", tags), "v1.10.0")

    def test_stable_skips_prereleases(self):
        self.assertEqual(cl.previous_tag("v1.2.0", ["v1.1.0", "v1.2.0-rc.1"]), "v1.1.0")

    def test_prerelease_can_follow_prerelease(self):
        self.assertEqual(cl.previous_tag("v1.2.0-rc.2", ["v1.1.0", "v1.2.0-rc.1"]), "v1.2.0-rc.1")
        self.assertEqual(cl.previous_tag("v1.2.0-rc.10", ["v1.2.0-rc.9", "v1.2.0-rc.2"]), "v1.2.0-rc.9")

    def test_ignores_non_semver_and_higher_tags(self):
        self.assertEqual(cl.previous_tag("v1.0.1", ["latest", "v1.0", "v1.0.0", "v9.9.9"]), "v1.0.0")

    def test_bad_current_tag_raises(self):
        with self.assertRaises(ValueError):
            cl.previous_tag("1.0.0", [])


class Classify(unittest.TestCase):
    def test_conventional_types(self):
        self.assertEqual(cl.classify("feat(api): add invoices"), ("Added", "add invoices", False))
        self.assertEqual(cl.classify("fix: stop double spend"), ("Fixed", "stop double spend", False))
        self.assertEqual(cl.classify("refactor(core): split module")[0], "Changed")
        self.assertEqual(cl.classify("security: rotate keys")[0], "Security")
        self.assertEqual(cl.classify("fix(security): close hole")[0], "Security")

    def test_breaking_bang(self):
        self.assertEqual(cl.classify("feat(api)!: drop v1"), ("Added", "drop v1", True))

    def test_plain_english_subjects_are_kept_verbatim(self):
        subj = "Fix stock lost-update: lock the row before read-modify-write in adjust_stock (P0-8 / A-25)"
        self.assertEqual(cl.classify(subj), ("Fixed", subj, False))
        subj2 = "Agent engine: bounded multi-step tool loop with approval gate (W2/W5/W6/W22)"
        self.assertEqual(cl.classify(subj2), ("Changed", subj2, False))
        self.assertEqual(cl.classify("Add search endpoint")[0], "Added")
        self.assertEqual(cl.classify("Guard KYC decisions against re-actioning (P0-8)")[0], "Changed")

    def test_skips_merges_and_deploy_bot(self):
        self.assertIsNone(cl.classify("Merge branch 'x' into master"))
        self.assertIsNone(cl.classify("Merge pull request #4 from a/b"))
        self.assertIsNone(cl.classify("deploy(staging): bump images to abc123"))
        self.assertIsNone(cl.classify("   "))


class BuildNotes(unittest.TestCase):
    def test_grouping_order_and_no_invention(self):
        commits = [("a1", "feat: A"), ("b2", "fix: B"), ("c3", "security: C"), ("d4", "chore: D")]
        notes = cl.build_notes(commits, "v1.0.0", "v0.9.0", "https://github.com/o/r/")
        self.assertLess(notes.index("### Security"), notes.index("### Fixed"))
        self.assertLess(notes.index("### Fixed"), notes.index("### Added"))
        self.assertLess(notes.index("### Added"), notes.index("### Changed"))
        bullets = [ln for ln in notes.splitlines() if ln.startswith("- ")]
        self.assertEqual(sorted(bullets), sorted(["- A (a1)", "- B (b2)", "- C (c3)", "- D (d4)"]))
        self.assertIn("https://github.com/o/r/compare/v0.9.0...v1.0.0", notes)

    def test_empty_sections_omitted_and_empty_range(self):
        notes = cl.build_notes([("a1", "fix: only")], "v1.0.0", None)
        self.assertIn("### Fixed", notes)
        self.assertNotIn("### Added", notes)
        self.assertIn("First tagged release", notes)
        empty = cl.build_notes([], "v1.0.1", "v1.0.0")
        self.assertIn("No user-visible changes", empty)
        self.assertNotIn("###", empty)

    def test_breaking_marker(self):
        self.assertIn("- **BREAKING** drop v1 (a1)", cl.build_notes([("a1", "feat!: drop v1")], "v2.0.0", "v1.0.0"))


class GitIntegration(unittest.TestCase):
    """Real temporary repo: first tag (no previous tag) and second tag (range)."""

    def _git(self, cwd, *a):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", *a],
                       cwd=cwd, check=True, capture_output=True)

    def test_first_and_second_tag(self):
        with tempfile.TemporaryDirectory() as d:
            self._git(d, "init", "-q")
            for i, subj in enumerate(["feat: one", "fix: two"]):
                Path(d, f"f{i}").write_text("x")
                self._git(d, "add", ".")
                self._git(d, "commit", "-q", "-m", subj)
            self._git(d, "tag", "v0.1.0")
            Path(d, "g").write_text("x")
            self._git(d, "add", ".")
            self._git(d, "commit", "-q", "-m", "security: three")
            self._git(d, "tag", "v0.2.0")
            script = str(Path(__file__).resolve().parent / "changelog.py")
            first = subprocess.run([sys.executable, script, "--tag", "v0.1.0"], cwd=d, capture_output=True, text=True)
            self.assertEqual(first.returncode, 0, first.stderr)
            self.assertIn("- one (", first.stdout)
            self.assertIn("- two (", first.stdout)
            self.assertNotIn("three", first.stdout)
            self.assertIn("(none, first release)", first.stderr)
            second = subprocess.run([sys.executable, script, "--tag", "v0.2.0"], cwd=d, capture_output=True, text=True)
            self.assertIn("- three (", second.stdout)
            self.assertNotIn("- one", second.stdout)
            self.assertIn("previous tag: v0.1.0", second.stderr)


class VerifyVersion(unittest.TestCase):
    def _root(self, d, pkg=None, cargo=None):
        if pkg is not None:
            Path(d, "package.json").write_text(json.dumps({"version": pkg}))
        if cargo is not None:
            Path(d, "Cargo.toml").write_text(cargo)
        return Path(d)

    def test_match_and_mismatch(self):
        with tempfile.TemporaryDirectory() as d:
            root = self._root(d, pkg="2.0.0", cargo="[workspace]\nmembers=[]\n")
            self.assertTrue(vv.verify("v2.0.0", root)[0])
            ok, msgs = vv.verify("v2.0.1", root)
            self.assertFalse(ok)
            self.assertTrue(any("FAIL" in m for m in msgs))

    def test_cargo_workspace_version_enforced_when_present(self):
        with tempfile.TemporaryDirectory() as d:
            root = self._root(d, pkg="2.0.0", cargo='[workspace]\nmembers=[]\n[workspace.package]\nversion="1.9.0"\n')
            self.assertFalse(vv.verify("v2.0.0", root)[0])

    def test_bad_tag_shapes(self):
        with tempfile.TemporaryDirectory() as d:
            root = self._root(d, pkg="2.0.0")
            for bad in ("2.0.0", "v2.0", "v2.0.0.1", "vx.y.z", "v2.0.0-"):
                self.assertFalse(vv.verify(bad, root)[0], bad)
            self.assertTrue(vv.verify("v2.0.0", root)[0])

    def test_prerelease_matches_exact_version_only(self):
        with tempfile.TemporaryDirectory() as d:
            root = self._root(d, pkg="2.1.0-rc.1")
            self.assertTrue(vv.verify("v2.1.0-rc.1", root)[0])
            self.assertFalse(vv.verify("v2.1.0", root)[0])

    def test_missing_package_json_fails(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertFalse(vv.verify("v1.0.0", self._root(d, cargo="[workspace]\n"))[0])

    def test_real_repo_current_version(self):
        root = Path(__file__).resolve().parents[2]
        pkg = json.loads((root / "package.json").read_text(encoding="utf-8"))["version"]
        self.assertTrue(vv.verify(f"v{pkg}", root)[0])


if __name__ == "__main__":
    unittest.main()
