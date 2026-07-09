"""
Build/tag the senti-shujaa Ollama model from Modelfile.

Every ml_workers/ worker running the "ollama" backend expects a model
tagged exactly `senti-shujaa` in the local Ollama instance (that tag is
literally the SENTI_MODEL default across every worker - see
../ml_workers/model_backends/__init__.py). This script writes a temporary
Modelfile with the real FROM line substituted in and runs `ollama create`,
rather than you hand-editing Modelfile's placeholder FROM line and risking
it getting committed with a real local path in it.

Usage:
    # Bootstrap/testing with a real base model already in Ollama's library
    # (no fine-tuning yet, just to exercise the ml_workers/ HTTP path):
    python build_model.py --from qwen2.5:7b

    # Production, once training produces a real checkpoint:
    python build_model.py --from /path/to/shujaa-v1.gguf

    # Custom tag (default: senti-shujaa, matching every worker's default):
    python build_model.py --from qwen2.5:7b --tag senti-shujaa-dev
"""
import argparse
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

MODELFILE_TEMPLATE = Path(__file__).parent / "Modelfile"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--from", dest="from_source", required=True,
                         help="Ollama library model tag (e.g. qwen2.5:7b) or a local path to a GGUF checkpoint")
    parser.add_argument("--tag", default="senti-shujaa",
                         help="Model tag to create (default: senti-shujaa, matching every worker's SENTI_MODEL default)")
    args = parser.parse_args()

    if shutil.which("ollama") is None:
        print("[FAIL] 'ollama' not found on PATH. Install Ollama first: https://ollama.com/download")
        sys.exit(1)

    if not MODELFILE_TEMPLATE.exists():
        print(f"[FAIL] {MODELFILE_TEMPLATE} not found")
        sys.exit(1)

    template = MODELFILE_TEMPLATE.read_text(encoding="utf-8")
    if "FROM PLACEHOLDER_REPLACED_BY_BUILD_SCRIPT" not in template:
        print(f"[FAIL] {MODELFILE_TEMPLATE} doesn't contain the expected placeholder line - "
              "was it hand-edited? Restore the placeholder or edit this script to match.")
        sys.exit(1)

    filled = template.replace("FROM PLACEHOLDER_REPLACED_BY_BUILD_SCRIPT", f"FROM {args.from_source}")

    with tempfile.NamedTemporaryFile(mode="w", suffix=".Modelfile", delete=False, encoding="utf-8") as tmp:
        tmp.write(filled)
        tmp_path = tmp.name

    print(f"Building '{args.tag}' from '{args.from_source}'...")
    try:
        result = subprocess.run(
            ["ollama", "create", args.tag, "-f", tmp_path],
            capture_output=True, text=True,
        )
    finally:
        Path(tmp_path).unlink(missing_ok=True)

    print(result.stdout)
    if result.returncode != 0:
        print(result.stderr)
        print(f"\n[FAIL] 'ollama create' exited with code {result.returncode}")
        sys.exit(result.returncode)

    print(f"\n[OK] '{args.tag}' built successfully.")
    print(f"Verify with: ollama run {args.tag}")
    print(f"Every ml_workers/ worker using the ollama backend will pick this up automatically "
          f"if SENTI_MODEL={'unset (defaults to senti-shujaa)' if args.tag == 'senti-shujaa' else args.tag}.")


if __name__ == "__main__":
    main()
