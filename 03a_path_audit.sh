#!/usr/bin/env bash
# Phase 0 — Step 3a
# Audits the repo for stale references to OLD V2 paths inside build/config
# files, after 02_migrate_code.sh has physically moved the code.
#
# This does NOT modify anything. It only reports. Automated find-and-replace
# across Cargo.toml / package.json is deliberately avoided here because a
# wrong workspace-member path fails silently or confusingly — this needs
# a human or Claude Code reading actual file content to fix correctly.
#
# Run from repo root, AFTER 02_migrate_code.sh.

set -uo pipefail

ROOT="$(pwd)"
LOG="$ROOT/PATH_AUDIT.md"

OLD_PATHS=(
  "backend"
  "core/fee"
  "senti_mcp"
  "senti-sdk-rs"
  "senti_ml"
  "senti-sdk-py"
  "web/personal"
  "web/business"
  "web/institutional"
  "web/developer"
  "web/marketplace"
  "web/superadmin"
  "web/landing"
  "mobile/senti_personal"
  "mobile/senti_business"
  "senti-excel-addin"
  "senti-sheets-addin"
  "senti-sdk-ts"
  "senti-sdk-go"
  "validation-service"
  "infra/clickhouse"
  "infra/ansible"
  "k8s"
)

CONFIG_GLOBS=(
  "Cargo.toml"
  "*/Cargo.toml"
  "**/Cargo.toml"
  "package.json"
  "**/package.json"
  "Dockerfile"
  "**/Dockerfile"
  "docker-compose*.yml"
  "**/docker-compose*.yml"
  ".github/workflows/*.yml"
  "k8s/**/*.yml"
  "k8s/**/*.yaml"
  "infrastructure/**/*.yml"
  "infrastructure/**/*.yaml"
  "**/pyproject.toml"
  "**/requirements.txt"
  "**/tsconfig.json"
  "**/vite.config.ts"
  "**/vite.config.js"
)

echo "# Path Audit — Stale References to Old V2 Locations" > "$LOG"
echo "" >> "$LOG"
echo "Generated: $(date -u +"%Y-%m-%dT%H:%M:%SZ")" >> "$LOG"
echo "" >> "$LOG"
echo "Each section below lists files that still reference an old path." >> "$LOG"
echo "These need a manual fix (or Claude Code with file read access) to" >> "$LOG"
echo "point at the new location instead." >> "$LOG"
echo "" >> "$LOG"

TOTAL_HITS=0

for old in "${OLD_PATHS[@]}"; do
  echo "## References to \`$old\`" >> "$LOG"
  echo "" >> "$LOG"

  # Search across common config file types, excluding node_modules, target, .git
  HITS=$(grep -rn --include="Cargo.toml" --include="package.json" \
    --include="Dockerfile" --include="docker-compose*.yml" \
    --include="*.yml" --include="*.yaml" --include="pyproject.toml" \
    --include="requirements.txt" --include="tsconfig.json" \
    --include="vite.config.*" \
    --exclude-dir="node_modules" --exclude-dir="target" --exclude-dir=".git" \
    --exclude-dir="dist" --exclude-dir="build" \
    -- "$old" . 2>/dev/null || true)

  if [ -z "$HITS" ]; then
    echo "_None found._" >> "$LOG"
  else
    echo '```' >> "$LOG"
    echo "$HITS" >> "$LOG"
    echo '```' >> "$LOG"
    COUNT=$(echo "$HITS" | grep -c . || true)
    TOTAL_HITS=$((TOTAL_HITS + COUNT))
  fi
  echo "" >> "$LOG"
done

# Also flag any leftover _v2_ holding folders from the migration script,
# since these are temporary by design and should be empty once Step 2
# (the manual TODOs) is complete.
echo "## Remaining _v2_ Holding Folders" >> "$LOG"
echo "" >> "$LOG"
echo "These were created by 02_migrate_code.sh as safe landing spots for" >> "$LOG"
echo "code that needs manual splitting. None should remain once Phase 0" >> "$LOG"
echo "is fully complete." >> "$LOG"
echo "" >> "$LOG"

V2_FOLDERS=$(find . -type d -name "_v2_*" -not -path "*/node_modules/*" -not -path "*/target/*" -not -path "*/.git/*" 2>/dev/null || true)

if [ -z "$V2_FOLDERS" ]; then
  echo "_None remaining. Good — all manual splits are done._" >> "$LOG"
else
  echo '```' >> "$LOG"
  echo "$V2_FOLDERS" >> "$LOG"
  echo '```' >> "$LOG"
fi

echo "" >> "$LOG"
echo "## Summary" >> "$LOG"
echo "" >> "$LOG"
echo "- Total stale path references found: $TOTAL_HITS" >> "$LOG"
echo "- Remaining _v2_ holding folders: $(echo "$V2_FOLDERS" | grep -c . 2>/dev/null || echo 0)" >> "$LOG"
echo "" >> "$LOG"
echo "## How to Use This Report" >> "$LOG"
echo "" >> "$LOG"
echo "1. Work through each section above. For every file listed, open it" >> "$LOG"
echo "   and update the path to its new location per MIGRATION_LOG.md." >> "$LOG"
echo "2. Re-run this script after fixes to confirm the count drops to 0." >> "$LOG"
echo "3. Once both totals above are 0, attempt a full build:" >> "$LOG"
echo "   - \`cargo build --workspace\`" >> "$LOG"
echo "   - \`npm install && npm run build\` (or pnpm/yarn equivalent) in each web app" >> "$LOG"
echo "   - \`pip install -r requirements.txt\` in each Python service" >> "$LOG"
echo "   - \`docker compose build\`" >> "$LOG"
echo "4. Fix any remaining compile/import errors. These should be path-only" >> "$LOG"
echo "   fixes — no logic should need to change in Phase 0." >> "$LOG"

echo ""
echo "Audit complete."
echo "  Stale path references found: $TOTAL_HITS"
echo "  Remaining _v2_ holding folders: $(echo "$V2_FOLDERS" | grep -c . 2>/dev/null || echo 0)"
echo ""
echo "Full report: $LOG"
