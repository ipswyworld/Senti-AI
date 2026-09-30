#!/usr/bin/env python3
"""Fail if a rendered Kustomize overlay contains a `:latest` or untagged container image (audit C-6).

The base manifests under infrastructure/kubernetes/ still say `:latest`. The overlays under
infrastructure/kustomize/overlays/{staging,production} must pin every image through the `images:`
transformer (deploy.yml then bumps those entries to the real tag). This check renders each overlay and
fails on any image that would still float.

Usage:
    python scripts/ci/check_no_latest_images.py [--overlay DIR ...] [--renderer auto|kubectl|kustomize|python]
                                                [--reject-placeholder]

Renderer selection (`auto`, the default): `kubectl kustomize`, else `kustomize build`, else a small
built-in renderer (`python`) that walks the kustomization tree itself and applies the `images:`
transformer (name/newName/newTag/digest). The built-in one needs PyYAML and is only a fallback; the
real kustomize is authoritative. The chosen renderer is printed.

Exit: 0 = clean, 1 = violations, 2 = could not render/parse (fails closed).

`--reject-placeholder` additionally fails on the un-bumped placeholder tag. CI leaves it off (a fresh
overlay legitimately carries the placeholder until the first deploy bump); use it as a pre-deploy gate.
"""
from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any, Dict, Iterable, List, Optional, Tuple

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_OVERLAYS = [
    "infrastructure/kustomize/overlays/staging",
    "infrastructure/kustomize/overlays/production",
]
PLACEHOLDER_TAG = "unset-bumped-by-deploy-workflow"


def _yaml():
    try:
        import yaml  # type: ignore
    except ImportError:
        print("error: PyYAML is required (pip install pyyaml)", file=sys.stderr)
        raise SystemExit(2)
    return yaml


def image_problem(image: str) -> Optional[str]:
    """Return why an image reference is not pinned, or None if it is."""
    image = image.strip()
    if not image:
        return "empty image"
    if "@sha256:" in image:  # digest-pinned: immutable, fine even if a tag is also present
        return None
    last = image.rsplit("/", 1)[-1]  # a registry port (host:5000/img) must not count as a tag
    if ":" not in last:
        return "untagged (defaults to :latest)"
    tag = last.split(":", 1)[1]
    if tag == "":
        return "empty tag"
    if tag.lower() == "latest":
        return "uses :latest"
    return None


def collect_images(obj: Any, path: str = "") -> List[Tuple[str, str]]:
    """Every string under an `image` key, anywhere in a manifest, with where it was found."""
    found: List[Tuple[str, str]] = []
    if isinstance(obj, dict):
        for k, v in obj.items():
            here = f"{path}.{k}" if path else str(k)
            if k == "image" and isinstance(v, str):
                found.append((here, v))
            else:
                found.extend(collect_images(v, here))
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            found.extend(collect_images(v, f"{path}[{i}]"))
    return found


# ---------------------------------------------------------------- rendering ----------------------

def render_tool(kind: str, overlay: Path) -> str:
    cmd = ["kubectl", "kustomize", str(overlay)] if kind == "kubectl" else ["kustomize", "build", str(overlay)]
    res = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
    if res.returncode != 0:
        raise RuntimeError(f"`{' '.join(cmd[:2])}` failed for {overlay}:\n{res.stderr.strip()}")
    return res.stdout


def _split_image(ref: str) -> Tuple[str, Optional[str], Optional[str]]:
    """(name, tag, digest) of an image reference."""
    digest = None
    if "@" in ref:
        ref, digest = ref.split("@", 1)
    last = ref.rsplit("/", 1)[-1]
    tag = None
    if ":" in last:
        head = ref[: len(ref) - len(last)]
        base, tag = last.split(":", 1)
        ref = head + base
    return ref, tag, digest


def _apply_transformer(images: Iterable[Dict[str, Any]], ref: str) -> str:
    name, tag, digest = _split_image(ref)
    for rule in images:
        if rule.get("name") != name:
            continue
        new_name = rule.get("newName", name)
        if "digest" in rule:
            return f"{new_name}@{rule['digest']}"
        new_tag = rule.get("newTag", tag)
        out = new_name + (f":{new_tag}" if new_tag else "")
        return out + (f"@{digest}" if digest and not new_tag else "")
    return ref


def _load_kustomization(directory: Path) -> Tuple[Dict[str, Any], Path]:
    yaml = _yaml()
    for fname in ("kustomization.yaml", "kustomization.yml", "Kustomization"):
        p = directory / fname
        if p.is_file():
            return yaml.safe_load(p.read_text(encoding="utf-8")) or {}, p
    raise RuntimeError(f"no kustomization file in {directory}")


def render_python(overlay: Path) -> List[Dict[str, Any]]:
    """Minimal kustomize: resources (files and nested bases) + the `images:` transformer.

    Transformers are applied from the innermost base outwards, as kustomize does, so an overlay's
    `images:` rewrites what the base produced.
    """
    yaml = _yaml()

    def build(directory: Path, seen: Tuple[Path, ...]) -> List[Dict[str, Any]]:
        directory = directory.resolve()
        if directory in seen:
            raise RuntimeError(f"kustomization cycle at {directory}")
        kust, _ = _load_kustomization(directory)
        docs: List[Dict[str, Any]] = []
        for res in kust.get("resources", []) or []:
            target = (directory / res).resolve()
            if target.is_dir():
                docs.extend(build(target, seen + (directory,)))
            elif target.is_file():
                docs.extend(d for d in yaml.safe_load_all(target.read_text(encoding="utf-8")) if isinstance(d, dict))
            else:
                raise RuntimeError(f"{directory}: resource {res!r} not found")
        rules = kust.get("images", []) or []
        if rules:
            _rewrite_images(docs, rules)
        return docs

    def _rewrite_images(node: Any, rules: List[Dict[str, Any]]) -> None:
        if isinstance(node, dict):
            for k, v in node.items():
                if k == "image" and isinstance(v, str):
                    node[k] = _apply_transformer(rules, v)
                else:
                    _rewrite_images(v, rules)
        elif isinstance(node, list):
            for v in node:
                _rewrite_images(v, rules)

    return build(overlay, ())


def pick_renderer(choice: str) -> str:
    if choice != "auto":
        return choice
    if shutil.which("kubectl"):
        probe = subprocess.run(["kubectl", "kustomize", "--help"], capture_output=True, text=True)
        if probe.returncode == 0:
            return "kubectl"
    if shutil.which("kustomize"):
        return "kustomize"
    return "python"


def rendered_images(overlay: Path, renderer: str) -> List[Tuple[str, str, str]]:
    """(resource, field path, image) for every image in the rendered overlay."""
    yaml = _yaml()
    if renderer == "python":
        docs = render_python(overlay)
    else:
        docs = [d for d in yaml.safe_load_all(render_tool(renderer, overlay)) if isinstance(d, dict)]
    out = []
    for d in docs:
        rid = f"{d.get('kind', '?')}/{(d.get('metadata') or {}).get('name', '?')}"
        for where, image in collect_images(d):
            out.append((rid, where, image))
    return out


def check_overlay(overlay: Path, renderer: str, reject_placeholder: bool) -> Tuple[List[str], int]:
    problems: List[str] = []
    images = rendered_images(overlay, renderer)
    for rid, where, image in images:
        why = image_problem(image)
        if why is None and reject_placeholder and image.endswith(f":{PLACEHOLDER_TAG}"):
            why = "still the un-bumped placeholder tag"
        if why:
            problems.append(f"{overlay}: {rid} {where}: {image!r} {why}")
    return problems, len(images)


def main(argv: Optional[List[str]] = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--overlay", action="append", help="overlay directory (repeatable); default: staging and production")
    ap.add_argument("--renderer", choices=["auto", "kubectl", "kustomize", "python"], default="auto")
    ap.add_argument("--reject-placeholder", action="store_true")
    args = ap.parse_args(argv)

    renderer = pick_renderer(args.renderer)
    print(f"renderer: {renderer}")
    overlays = [Path(o) if Path(o).is_absolute() else ROOT / o for o in (args.overlay or DEFAULT_OVERLAYS)]
    failed = False
    for overlay in overlays:
        try:
            problems, n = check_overlay(overlay, renderer, args.reject_placeholder)
        except (RuntimeError, OSError) as exc:
            print(f"error: could not render {overlay}: {exc}", file=sys.stderr)
            return 2
        if n == 0:
            print(f"error: {overlay} rendered zero images; refusing to pass an empty render", file=sys.stderr)
            return 2
        if problems:
            failed = True
            print(f"FAIL {overlay.relative_to(ROOT) if overlay.is_relative_to(ROOT) else overlay}: {len(problems)} of {n} images")
            for p in problems:
                print(f"  - {p}")
        else:
            print(f"ok   {overlay.relative_to(ROOT) if overlay.is_relative_to(ROOT) else overlay}: {n} images, none `:latest` or untagged")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
