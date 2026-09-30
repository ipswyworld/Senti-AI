import sys
from pathlib import Path

# Make `ai_lab.evaluations` importable however pytest is invoked
# (ai_lab has no top-level __init__.py; it is a namespace package).
REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))
