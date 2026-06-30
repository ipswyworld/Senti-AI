#!/usr/bin/env bash
# Phase 0 — Step 2
# Migrates existing Senti V2 code into the new repository tree.
#
# SAFETY MODEL:
#   - Run this from the repo root, AFTER 01_create_tree.sh has been run.
#   - Requires a git repository (uses `git mv` to preserve file history).
#   - Every move checks the source exists before attempting it.
#   - Every action (moved / skipped / missing) is logged to MIGRATION_LOG.md
#   - Nothing is deleted. Nothing is force-overwritten.
#   - Safe to re-run: already-moved paths will simply be reported as "missing"
#     (because they no longer exist at the old location) and skipped.
#
# WHAT THIS SCRIPT DOES NOT DO:
#   - It does not split apart individual files inside a directory
#     (e.g. it will not pull auth handlers out of backend/src/api/mod.rs).
#     Those are flagged as TODOs at the bottom of MIGRATION_LOG.md for a
#     manual pass once the code can actually be read file-by-file.
#   - It does not fix import paths, Cargo.toml workspace members,
#     package.json paths, or Docker build contexts. That is Step 3.
#   - It does not touch CI/CD YAML. That is Step 4.

set -uo pipefail

ROOT="$(pwd)"
LOG="$ROOT/MIGRATION_LOG.md"

if [ ! -d ".git" ]; then
  echo "ERROR: This does not look like a git repository root."
  echo "Run this script from the root of the senti/ monorepo."
  exit 1
fi

echo "# Senti V2 → New Tree Migration Log" > "$LOG"
echo "" >> "$LOG"
echo "Generated: $(date -u +"%Y-%m-%dT%H:%M:%SZ")" >> "$LOG"
echo "" >> "$LOG"
echo "## Moves" >> "$LOG"
echo "" >> "$LOG"
echo "| Status | Source | Destination |" >> "$LOG"
echo "|--------|--------|-------------|" >> "$LOG"

MOVED=0
SKIPPED=0
MISSING=0

# move_dir <source> <destination>
# Moves SOURCE into DESTINATION using git mv if SOURCE exists.
# If DESTINATION already has content, moves SOURCE's *contents* into it
# rather than nesting source-inside-destination.
move_dir() {
  local src="$1"
  local dst="$2"

  if [ ! -e "$src" ]; then
    echo "| MISSING | \`$src\` | \`$dst\` |" >> "$LOG"
    MISSING=$((MISSING+1))
    return
  fi

  mkdir -p "$dst"

  # If destination is an empty dir we created in Phase 0, move contents in.
  if [ -d "$src" ]; then
    # Move each item inside src into dst, preserving git history per item.
    local moved_any=0
    shopt -s dotglob nullglob
    for item in "$src"/*; do
      [ -e "$item" ] || continue
      local base
      base="$(basename "$item")"
      if [ -e "$dst/$base" ]; then
        echo "| CONFLICT | \`$item\` | \`$dst/$base\` (already exists — needs manual merge) |" >> "$LOG"
        SKIPPED=$((SKIPPED+1))
      else
        git mv "$item" "$dst/$base" 2>>"$LOG.errors" || mv "$item" "$dst/$base"
        moved_any=1
      fi
    done
    shopt -u dotglob nullglob
    # Remove now-empty source dir
    rmdir "$src" 2>/dev/null || true
    if [ "$moved_any" -eq 1 ]; then
      echo "| MOVED | \`$src/*\` | \`$dst/\` |" >> "$LOG"
      MOVED=$((MOVED+1))
    fi
  else
    # Single file
    local base
    base="$(basename "$src")"
    if [ -e "$dst/$base" ]; then
      echo "| CONFLICT | \`$src\` | \`$dst/$base\` (already exists) |" >> "$LOG"
      SKIPPED=$((SKIPPED+1))
    else
      git mv "$src" "$dst/$base" 2>>"$LOG.errors" || mv "$src" "$dst/$base"
      echo "| MOVED | \`$src\` | \`$dst/$base\` |" >> "$LOG"
      MOVED=$((MOVED+1))
    fi
  fi
}

echo ""
echo "Starting migration..."
echo ""

# ════════════════════════════════════════════════════════════════
# 1. RUST CONTROL PLANE GATEWAY  (backend/)
#    NOTE: backend/ as a whole goes to core/api as a holding location.
#    Internal split (auth → core/authentication, agent.rs → swarms,
#    intent router → brain/orchestration, etc.) is a manual TODO —
#    see bottom of log. Moving the whole tree first prevents losing
#    any files while that split is planned properly.
# ════════════════════════════════════════════════════════════════
move_dir "backend/src"            "core/api/_v2_backend_src"
move_dir "backend/migrations"     "data/warehouse/_v2_postgres_migrations"
move_dir "backend"                "core/api/_v2_backend_root"

# ════════════════════════════════════════════════════════════════
# 2. FINANCIAL & AI CORE  (core/)
# ════════════════════════════════════════════════════════════════
move_dir "core/fee"               "fee/_v2_fee_source"
move_dir "core"                   "core/_v2_remaining_core"

# ════════════════════════════════════════════════════════════════
# 3. MCP GATEWAY
# ════════════════════════════════════════════════════════════════
move_dir "senti_mcp"              "connectors/ai/mcp/client/_v2_senti_mcp"

# ════════════════════════════════════════════════════════════════
# 4. RUST SDK
# ════════════════════════════════════════════════════════════════
move_dir "senti-sdk-rs"           "sdk/rust"

# ════════════════════════════════════════════════════════════════
# 5. PYTHON ML WORKERS
# ════════════════════════════════════════════════════════════════
move_dir "senti_ml/workers"           "brain/shujaa/_v2_ml_workers"
move_dir "senti_ml/superpacks"        "intelligence/domain_intelligence/_v2_superpacks"
move_dir "senti_ml/data_pipeline"     "knowledge/ingestion/_v2_data_pipeline"
move_dir "senti_ml/docgen"            "experience/artifact_engine/_v2_docgen"
move_dir "senti_ml/integrations"      "connectors/_v2_ml_integrations"
move_dir "senti_ml"                   "models/_v2_remaining_senti_ml"

# ════════════════════════════════════════════════════════════════
# 6. PYTHON SDK
# ════════════════════════════════════════════════════════════════
move_dir "senti-sdk-py"           "sdk/python"

# ════════════════════════════════════════════════════════════════
# 7. WEB PORTALS  (web/)
# ════════════════════════════════════════════════════════════════
move_dir "web/personal"           "apps/web/personal/_v2_source"
move_dir "web/business"           "apps/web/business/_v2_source"
move_dir "web/institutional"      "apps/web/institutional/_v2_source"
move_dir "web/developer"          "apps/web/developer_portal/_v2_source"
move_dir "web/marketplace"        "apps/web/marketplace/_v2_source"
move_dir "web/superadmin"         "control_panel/superadmin/_v2_source"
move_dir "web/landing"            "apps/web/landing/_v2_source"
move_dir "web"                    "apps/web/_v2_remaining_web"

# ════════════════════════════════════════════════════════════════
# 8. MOBILE APPS  (mobile/)
# ════════════════════════════════════════════════════════════════
move_dir "mobile/senti_personal"  "apps/mobile/personal/_v2_source"
move_dir "mobile/senti_business"  "apps/mobile/business/_v2_source"
move_dir "mobile"                 "apps/mobile/_v2_remaining_mobile"

# ════════════════════════════════════════════════════════════════
# 9. OFFICE ADD-INS
# ════════════════════════════════════════════════════════════════
move_dir "senti-excel-addin"      "connectors/productivity/excel"
move_dir "senti-sheets-addin"     "connectors/productivity/google_sheets"

# ════════════════════════════════════════════════════════════════
# 10. TYPESCRIPT SDK
# ════════════════════════════════════════════════════════════════
move_dir "senti-sdk-ts"           "sdk/typescript"

# ════════════════════════════════════════════════════════════════
# 11. GO SDK  (kept — internal Go daemons reviewed separately, see TODO)
# ════════════════════════════════════════════════════════════════
move_dir "senti-sdk-go"           "sdk/go"

# ════════════════════════════════════════════════════════════════
# 12. JAVA VALIDATION SERVICE  (retiring per Phase 1 — language cleanup)
#     Moved, not deleted, so it can be referenced while writing the
#     Rust replacement in core/validation/.
# ════════════════════════════════════════════════════════════════
move_dir "validation-service"     "core/validation/_v2_java_validation_service_RETIRING"

# ════════════════════════════════════════════════════════════════
# 13. CLICKHOUSE / OLAP
# ════════════════════════════════════════════════════════════════
move_dir "infra/clickhouse"       "data/warehouse/_v2_clickhouse"

# ════════════════════════════════════════════════════════════════
# 14. INFRASTRUCTURE
# ════════════════════════════════════════════════════════════════
move_dir "k8s"                    "infrastructure/kubernetes/_v2_source"
move_dir "infra/ansible"          "infrastructure/deployment/_v2_ansible"
move_dir "infra"                  "infrastructure/_v2_remaining_infra"

# ════════════════════════════════════════════════════════════════
# 15. DOCKER  (top-level docker/ already exists in new tree — merge contents)
# ════════════════════════════════════════════════════════════════
move_dir "docker"                 "docker/_v2_source"

# ════════════════════════════════════════════════════════════════
# 16. SCRIPTS  (top-level scripts/ already exists in new tree — merge contents)
# ════════════════════════════════════════════════════════════════
move_dir "scripts"                "scripts/_v2_source"

# ════════════════════════════════════════════════════════════════
# SUMMARY
# ════════════════════════════════════════════════════════════════
{
  echo ""
  echo "## Summary"
  echo ""
  echo "- Moved: $MOVED"
  echo "- Skipped (conflict): $SKIPPED"
  echo "- Missing (source not found): $MISSING"
  echo ""
  echo "## Manual TODOs Before Phase 0 Is Complete"
  echo ""
  echo "These require actually reading the code, not blind directory moves."
  echo "Recommended: hand these to Claude Code with read access to the repo."
  echo ""
  echo "1. **Split \`core/api/_v2_backend_src\`** into its real homes:"
  echo "   - Axum router setup, middleware → \`core/api/\`"
  echo "   - JWT/WebAuthn/OIDC handlers → \`core/authentication/\`"
  echo "   - Intent router → \`brain/orchestration/\`"
  echo "   - Safety policy gate → \`brain/shujaa/safety/\`"
  echo "   - Tool registry → \`registry/tools/\`"
  echo "   - \`backend/src/api/agent.rs\` (Go daemon metrics handler) → \`swarms/control_plane/\`"
  echo "     (the Go monitoring daemon itself is being phased out per Phase 1 —"
  echo "     confirm with the language cleanup plan before deleting the handler)"
  echo "   - SQLx connection pooling / PostgreSQL setup → \`data/\` (warehouse or core, depending on table)"
  echo ""
  echo "2. **Split \`fee/_v2_fee_source\`**:"
  echo "   - PAYE/NSSF/SHA/Housing Levy formulas → \`fee/formulas/taxation/\` and \`fee/formulas/payroll/\`"
  echo "   - Double-entry ledger → \`fee/double_entry/\` and \`core/ledger/\`"
  echo "   - Begin restructuring into compute engines per Phase 2 plan"
  echo "     (\`fee/compute_engines/tax_engine\`, \`fee/compute_engines/payroll_engine\`, etc.)"
  echo ""
  echo "3. **Split \`core/_v2_remaining_core\`**:"
  echo "   - Anything not already covered above — review file by file."
  echo ""
  echo "4. **Split \`brain/shujaa/_v2_ml_workers\`**:"
  echo "   - FastAPI services for narration/summarization → \`brain/shujaa/narration/\`"
  echo "   - Embedding generation → \`models/embeddings/\`"
  echo "   - RLM structured analysis → \`brain/shujaa/reasoning/\`"
  echo ""
  echo "5. **Split \`intelligence/domain_intelligence/_v2_superpacks\`**:"
  echo "   - PyTorch models + train_superpacks.py → distribute into"
  echo "     \`intelligence/domain_intelligence/<relevant domain>/\` per superpack"
  echo ""
  echo "6. **Split \`connectors/_v2_ml_integrations\`**:"
  echo "   - Webhook simulators → \`platform/api/\` (or sandbox area, confirm)"
  echo "   - Equity JENGA open banking → \`connectors/banking/equity_jenga/\`"
  echo "   - WhatsApp dispatcher → \`connectors/communication/whatsapp/\`"
  echo "   - ERP hooks (QuickBooks, Xero) → \`connectors/erp/quickbooks/\` and new \`connectors/erp/xero/\`"
  echo ""
  echo "7. **Review \`apps/web/_v2_remaining_web\` and \`apps/mobile/_v2_remaining_mobile\`**"
  echo "   for any shared component libraries that should land in"
  echo "   \`apps/web/shared/\` or \`apps/mobile/shared/\`."
  echo ""
  echo "8. **Resolve any CONFLICT entries above** — these mean a destination"
  echo "   folder already had content (likely a placeholder or earlier partial"
  echo "   move) and needs manual merging."
  echo ""
  echo "9. **\`core/validation/_v2_java_validation_service_RETIRING\`**:"
  echo "   keep as reference only while the Rust XML/JSON regulatory schema"
  echo "   validator is built in \`core/validation/\`. Delete once the Rust"
  echo "   replacement passes the same regulatory test vectors."
  echo ""
  echo "## Next Steps (Step 3 and 4 — not part of this script)"
  echo ""
  echo "- Step 3: Fix Cargo.toml workspace members, package.json paths,"
  echo "  Python import paths, Docker build contexts to point at new locations."
  echo "- Step 4: Update .github/workflows/*.yml, k8s manifests, and"
  echo "  docker-compose files to reference new paths."
  echo "- Run full test suite. Fix anything broken by path changes only"
  echo "  (no logic changes should be needed in Phase 0)."
} >> "$LOG"

echo ""
echo "Migration pass complete."
echo "  Moved:   $MOVED"
echo "  Skipped: $SKIPPED"
echo "  Missing: $MISSING"
echo ""
echo "Full report written to: $LOG"
echo "Review the Manual TODOs section before considering Phase 0 done."
