"""Tests for check_no_latest_images.py. Run: python -m unittest discover -s scripts/ci -p "test_*.py" -v"""
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_no_latest_images as chk  # noqa: E402

DEPLOY = """apiVersion: apps/v1
kind: Deployment
metadata: {name: web}
spec:
  template:
    spec:
      initContainers:
        - {name: init, image: %s}
      containers:
        - {name: web, image: %s}
"""


def make_tree(root: Path, base_images=("gcr.io/x/web:latest", "busybox"), overlay_images=None):
    (root / "base").mkdir()
    (root / "base" / "d.yaml").write_text(DEPLOY % base_images)
    (root / "base" / "kustomization.yaml").write_text("resources: [d.yaml]\n")
    (root / "ov").mkdir()
    body = "resources: [../base]\n"
    if overlay_images:
        body += "images:\n" + "".join(f"  - {{name: {n}, newTag: {t}}}\n" for n, t in overlay_images)
    (root / "ov" / "kustomization.yaml").write_text(body)
    return root / "ov"


class ImageProblem(unittest.TestCase):
    def test_bad(self):
        for ref in ("nginx", "nginx:latest", "nginx:LATEST", "gcr.io/a/b", "gcr.io/a/b:", "localhost:5000/img", ""):
            self.assertIsNotNone(chk.image_problem(ref), ref)

    def test_good(self):
        for ref in ("nginx:1.25", "gcr.io/a/b:sha-abc", "localhost:5000/img:1", "img@sha256:" + "a" * 64,
                    "img:latest@sha256:" + "a" * 64):
            self.assertIsNone(chk.image_problem(ref), ref)


class PythonRenderer(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def test_unpinned_overlay_fails_and_reports_both_images(self):
        ov = make_tree(self.tmp)
        problems, n = chk.check_overlay(ov, "python", False)
        self.assertEqual(n, 2)
        self.assertEqual(len(problems), 2)

    def test_pinned_overlay_passes(self):
        ov = make_tree(self.tmp, overlay_images=[("gcr.io/x/web", "v1"), ("busybox", "1.36")])
        problems, n = chk.check_overlay(ov, "python", False)
        self.assertEqual((problems, n), ([], 2))

    def test_partially_pinned_overlay_fails(self):
        ov = make_tree(self.tmp, overlay_images=[("gcr.io/x/web", "v1")])
        problems, _ = chk.check_overlay(ov, "python", False)
        self.assertEqual(len(problems), 1)
        self.assertIn("busybox", problems[0])

    def test_overlay_pinning_to_latest_fails(self):
        ov = make_tree(self.tmp, overlay_images=[("gcr.io/x/web", "latest"), ("busybox", "1")])
        problems, _ = chk.check_overlay(ov, "python", False)
        self.assertEqual(len(problems), 1)

    def test_placeholder_only_rejected_on_request(self):
        ov = make_tree(self.tmp, overlay_images=[("gcr.io/x/web", chk.PLACEHOLDER_TAG), ("busybox", "1")])
        self.assertEqual(chk.check_overlay(ov, "python", False)[0], [])
        self.assertEqual(len(chk.check_overlay(ov, "python", True)[0]), 1)

    def test_main_exit_codes(self):
        bad = make_tree(self.tmp)
        self.assertEqual(chk.main(["--overlay", str(bad), "--renderer", "python"]), 1)
        good_root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, good_root, True)
        good = make_tree(good_root, overlay_images=[("gcr.io/x/web", "v1"), ("busybox", "1")])
        self.assertEqual(chk.main(["--overlay", str(good), "--renderer", "python"]), 0)
        self.assertEqual(chk.main(["--overlay", str(self.tmp / "missing"), "--renderer", "python"]), 2)


class RealOverlays(unittest.TestCase):
    def test_repo_overlays_clean_with_builtin_renderer(self):
        self.assertEqual(chk.main(["--renderer", "python"]), 0)

    def test_repo_overlays_clean_with_real_kustomize_if_present(self):
        renderer = chk.pick_renderer("auto")
        if renderer == "python":
            self.skipTest("no kubectl/kustomize installed")
        self.assertEqual(chk.main(["--renderer", renderer]), 0)

    def test_base_alone_would_fail(self):
        problems, _ = chk.check_overlay(chk.ROOT / "infrastructure" / "kubernetes", "python", False)
        self.assertTrue(any(":latest" in p for p in problems))


if __name__ == "__main__":
    unittest.main()
