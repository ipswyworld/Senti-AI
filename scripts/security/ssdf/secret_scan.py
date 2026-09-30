# scripts/security/ssdf/secret_scan.py
# SSDF PW.7 - Detect hardcoded secrets in source code before commit

import re, sys, os, logging
from pathlib import Path
from typing import Iterator

logging.basicConfig(level="INFO", format="%(asctime)s %(levelname)s %(message)s")
logger = logging.getLogger("secret_scan")

# Patterns to detect - never commit these
SECRET_PATTERNS = [
    (r'(?i)(password|passwd|pwd)\s*=\s*["\'][^"\']{6,}["\']',          "hardcoded_password"),
    (r'(?i)(api[_-]?key|apikey)\s*[:=]\s*["\'][a-zA-Z0-9\-_]{16,}["\']', "hardcoded_api_key"),
    (r'(?i)(secret[_-]?key|secret)\s*[:=]\s*["\'][a-zA-Z0-9\-_]{16,}["\']', "hardcoded_secret"),
    (r'sk-[a-zA-Z0-9]{48}',                                             "openai_key"),
    (r'AKIA[0-9A-Z]{16}',                                               "aws_access_key"),
    (r'(?i)bearer\s+[a-zA-Z0-9\-_\.]{20,}',                            "bearer_token"),
    (r'-----BEGIN (RSA |EC )?PRIVATE KEY-----',                         "private_key"),
    (r'(?i)zoho[_-]?client[_-]?secret\s*=\s*["\'][^"\']+["\']',        "zoho_secret"),
    (r'(?i)mpesa[_-]?(consumer[_-]?secret|passkey)\s*=\s*["\'][^"\']+["\']', "mpesa_secret"),
    (r'(?i)database[_-]?url\s*=\s*["\']postgresql://[^"\']+["\']',     "db_credentials_inline"),
    (r'(?i)redis[_-]?url\s*=\s*["\']redis://:?[^@\s"\']+@[^"\']+["\']',"redis_credentials_inline"),
]

# Files and directories to skip
SKIP_PATHS = {
    ".git", "node_modules", "target", "__pycache__", ".venv",
    ".claude",                                   # agent worktrees: duplicate checkouts of this repo
    "dist", "build", ".next",                    # generated bundles; the source they came from is scanned
    "pki", "*.test.*", "*.spec.*", "test_", "_test.rs",
}

SCAN_EXTENSIONS = {".rs", ".py", ".ts", ".tsx", ".js", ".jsx", ".java", ".toml", ".yaml", ".yml", ".env.example"}


def should_skip(path: Path) -> bool:
    for skip in SKIP_PATHS:
        if skip.startswith("*"):
            if skip[1:] in path.name: return True
        elif skip in path.parts:
            return True
    return False


# A value that is obviously a placeholder, not a credential: a run of x's, CHANGE_ME / changeme, "your_...",
# "example", "<...>". Deliberately narrow so a real-looking value is still reported.
PLACEHOLDER = re.compile(r"(?i)x{6,}|change[_-]?me|your[_-]|example|placeholder|<[^>]+>")
ALLOW_MARKER = "secret-scan: allow"      # put on the line, with a reason, to accept a known non-secret


def is_placeholder(text: str) -> bool:
    return bool(PLACEHOLDER.search(text))


def scan_file(path: Path) -> list[dict]:
    findings = []
    try:
        content = path.read_text(errors="ignore")
        for pattern, secret_type in SECRET_PATTERNS:
            for match in re.finditer(pattern, content):
                line_num = content[:match.start()].count('\n') + 1
                line_text = content.splitlines()[line_num - 1]
                if is_placeholder(match.group(0)) or ALLOW_MARKER in line_text:
                    continue
                findings.append({
                    "file":        str(path),
                    "line":        line_num,
                    "type":        secret_type,
                    "snippet":     match.group(0)[:60] + "...",   # Truncated for safety
                })
    except Exception as e:
        logger.warning(f"Could not scan {path}: {e}")
    return findings


def scan_directory(root: str = ".") -> list[dict]:
    all_findings = []
    for path in Path(root).rglob("*"):
        if path.is_file() and path.suffix in SCAN_EXTENSIONS and not should_skip(path):
            all_findings.extend(scan_file(path))
    return all_findings


if __name__ == "__main__":
    root     = sys.argv[1] if len(sys.argv) > 1 else "."
    findings = scan_directory(root)

    if findings:
        logger.critical(f"SECRET SCAN FAILED - {len(findings)} potential secret(s) detected:")
        for f in findings:
            logger.critical(f"  {f['file']}:{f['line']} [{f['type']}] {f['snippet']}")
        sys.exit(1)

    logger.info("Secret scan PASSED - no hardcoded secrets detected")
    sys.exit(0)
