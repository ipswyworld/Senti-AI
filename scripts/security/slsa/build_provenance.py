# scripts/security/slsa/build_provenance.py
# SLSA Level 2 - Generate build provenance attestation for every artifact

import json, hashlib, subprocess, os, sys, logging
from datetime import datetime, timezone
from pathlib import Path

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("slsa_provenance")


def git_commit_sha() -> str:
    try:
        return subprocess.check_output(
            ["git", "rev-parse", "HEAD"], text=True
        ).strip()
    except Exception:
        return "unknown"


def git_repo_url() -> str:
    try:
        return subprocess.check_output(
            ["git", "remote", "get-url", "origin"], text=True
        ).strip()
    except Exception:
        return "unknown"


def sha256_file(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def generate_provenance(artifact_path: str, builder_id: str = "senti-local-build",
                        digest: str | None = None, output_path: str | None = None) -> dict:
    """Provenance for a local file, or for a pushed container image.

    For an image, pass the registry reference as artifact_path and the
    sha256 digest the registry returned (e.g. docker/build-push-action's
    `digest` output); there is no local file to hash.
    """
    artifact = Path(artifact_path)
    if digest:
        digest = digest.split(":", 1)[1] if digest.startswith("sha256:") else digest
        subject_name = artifact_path.split("@", 1)[0]
    else:
        if not artifact.exists():
            raise FileNotFoundError(f"Artifact not found: {artifact_path}")
        digest = sha256_file(artifact_path)
        subject_name = artifact.name

    commit  = git_commit_sha()
    repo    = git_repo_url()
    now_utc = datetime.now(timezone.utc).isoformat()

    provenance = {
        "_type":    "https://in-toto.io/Statement/v0.1",
        "subject": [{
            "name":   subject_name,
            "digest": {"sha256": digest},
        }],
        "predicateType": "https://slsa.dev/provenance/v0.2",
        "predicate": {
            "builder": {
                "id": builder_id,
            },
            "buildType": "https://senti.ai/build/v1",
            "invocation": {
                "configSource": {
                    "uri":        f"{repo}@{commit}",
                    "digest":     {"sha1": commit},
                    "entryPoint": "scripts/security/slsa/build_provenance.py",
                },
                "parameters": {
                    "artifact": artifact_path,
                },
                "environment": {
                    "GITHUB_ACTOR":     os.getenv("GITHUB_ACTOR", "local"),
                    "GITHUB_WORKFLOW":  os.getenv("GITHUB_WORKFLOW", "local"),
                    "RUNNER_OS":        os.getenv("RUNNER_OS", sys.platform),
                },
            },
            "metadata": {
                "buildInvocationId":  os.getenv("GITHUB_RUN_ID", "local"),
                "buildStartedOn":     now_utc,
                "buildFinishedOn":    now_utc,
                "completeness": {
                    "parameters":    True,
                    "environment":   True,
                    "materials":     False,
                },
                "reproducible": False,
            },
            "materials": [{
                "uri":    f"git+{repo}",
                "digest": {"sha1": commit},
            }],
        },
    }

    output_path = output_path or f"{artifact_path}.provenance.json"
    with open(output_path, "w") as f:
        json.dump(provenance, f, indent=2)

    logger.info(f"Provenance generated: {output_path}")
    logger.info(f"Artifact SHA-256: {digest}")
    logger.info(f"Git commit:       {commit}")
    return provenance


if __name__ == "__main__":
    import argparse
    ap = argparse.ArgumentParser(description="Generate SLSA provenance for a file or a pushed image")
    ap.add_argument("artifact", help="local file path, or an image reference when --digest is given")
    ap.add_argument("--digest", help="sha256 digest of a pushed image (no local file is read)")
    ap.add_argument("--out", help="where to write the provenance JSON (default: <artifact>.provenance.json)")
    args = ap.parse_args()
    if args.digest is None and not Path(args.artifact).exists():
        logger.error("Artifact not found: %s (for an image, pass --digest)", args.artifact)
        sys.exit(1)
    generate_provenance(args.artifact, digest=args.digest, output_path=args.out)
