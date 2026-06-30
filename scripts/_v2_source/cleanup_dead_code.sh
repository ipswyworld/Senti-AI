#!/usr/bin/env bash
# scripts/cleanup_dead_code.sh
# Removes confirmed dead files from the audit report.
# Run once from repo root. Irreversible - commit before running.

set -euo pipefail

echo "=== Senti V2 Codebase Cleanup ==="

# FIX 3A: Remove dead legacy frontend/ folder at repo root
# (active apps are in web/ and frontend/apps/)
if [ -d "./frontend/src" ] && [ ! -f "./frontend/package.json" ]; then
  echo "Removing dead ./frontend/ (no package.json, not a real app)"
  rm -rf ./frontend/
  echo "  Done: ./frontend/ removed"
fi

# Remove empty __pycache__ artifacts
find . -type d -name "__pycache__" \
  -not -path "./.git/*" \
  -not -path "./node_modules/*" \
  -exec rm -rf {} + 2>/dev/null || true
echo "  Done: __pycache__ dirs removed"

# Remove .DS_Store files
find . -name ".DS_Store" -delete 2>/dev/null || true
echo "  Done: .DS_Store files removed"

# Remove *.pyc files
find . -name "*.pyc" -delete 2>/dev/null || true
echo "  Done: *.pyc files removed"

echo ""
echo "=== Cleanup complete ==="
echo "Note: web/cto/ and web/hr/ folders not removed automatically."
echo "Review them manually - they may contain customizations."
echo "If they are confirmed clones of web/superadmin/, delete with:"
echo "  rm -rf web/cto web/hr"
