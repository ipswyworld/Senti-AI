# scripts/security/slsa/verify_provenance.py
# Verify a build artifact against its provenance attestation

import json, hashlib, sys, logging
from pathlib import Path

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("slsa_verify")


def sha256_file(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def verify_provenance(artifact_path: str) -> bool:
    provenance_path = f"{artifact_path}.provenance.json"

    if not Path(provenance_path).exists():
        logger.error(f"No provenance file found: {provenance_path}")
        return False

    with open(provenance_path) as f:
        provenance = json.load(f)

    subjects = provenance.get("subject", [])
    if not subjects:
        logger.error("Provenance has no subjects")
        return False

    expected_digest = subjects[0].get("digest", {}).get("sha256", "")
    actual_digest   = sha256_file(artifact_path)

    if expected_digest != actual_digest:
        logger.critical(
            f"PROVENANCE MISMATCH - artifact has been tampered\n"
            f"  Expected: {expected_digest}\n"
            f"  Actual:   {actual_digest}"
        )
        return False

    logger.info(f"Provenance VERIFIED: {artifact_path}")
    logger.info(f"SHA-256: {actual_digest}")
    return True


if __name__ == "__main__":
    if len(sys.argv) < 2:
        logger.error("Usage: python verify_provenance.py <artifact_path>")
        sys.exit(1)
    ok = verify_provenance(sys.argv[1])
    sys.exit(0 if ok else 1)
