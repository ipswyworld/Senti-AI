# Senti V2 → New Tree Migration Log

Generated: 2026-06-30T05:52:27Z

## Moves

| Status | Source | Destination |
|--------|--------|-------------|
| MOVED | `backend/src/*` | `core/api/_v2_backend_src/` |
| MOVED | `backend/migrations/*` | `data/warehouse/_v2_postgres_migrations/` |
| MOVED | `backend/*` | `core/api/_v2_backend_root/` |
| MISSING | `core/fee` | `fee/_v2_fee_source` |
| MOVED | `core/*` | `core/_v2_remaining_core/` |
| MOVED | `senti_mcp/*` | `connectors/ai/mcp/client/_v2_senti_mcp/` |
| MOVED | `senti-sdk-rs/*` | `sdk/rust/` |
| MOVED | `senti_ml/workers/*` | `brain/shujaa/_v2_ml_workers/` |
| MOVED | `senti_ml/superpacks/*` | `intelligence/domain_intelligence/_v2_superpacks/` |
| MOVED | `senti_ml/data_pipeline/*` | `knowledge/ingestion/_v2_data_pipeline/` |
| MOVED | `senti_ml/docgen/*` | `experience/artifact_engine/_v2_docgen/` |
| MOVED | `senti_ml/integrations/*` | `connectors/_v2_ml_integrations/` |
| MOVED | `senti_ml/*` | `models/_v2_remaining_senti_ml/` |
| MOVED | `senti-sdk-py/*` | `sdk/python/` |
| MOVED | `web/personal/*` | `apps/web/personal/_v2_source/` |
| MOVED | `web/business/*` | `apps/web/business/_v2_source/` |
| MOVED | `web/institutional/*` | `apps/web/institutional/_v2_source/` |
| MISSING | `web/developer` | `apps/web/developer_portal/_v2_source` |
| MOVED | `web/marketplace/*` | `apps/web/marketplace/_v2_source/` |
| MOVED | `web/superadmin/*` | `control_panel/superadmin/_v2_source/` |
| MOVED | `web/landing/*` | `apps/web/landing/_v2_source/` |
| MOVED | `web/*` | `apps/web/_v2_remaining_web/` |
| MOVED | `mobile/senti_personal/*` | `apps/mobile/personal/_v2_source/` |
| MOVED | `mobile/senti_business/*` | `apps/mobile/business/_v2_source/` |
| MOVED | `senti-excel-addin/*` | `connectors/productivity/excel/` |
| MOVED | `senti-sheets-addin/*` | `connectors/productivity/google_sheets/` |
| MOVED | `senti-sdk-ts/*` | `sdk/typescript/` |
| MOVED | `senti-sdk-go/*` | `sdk/go/` |
| MOVED | `validation-service/*` | `core/validation/_v2_java_validation_service_RETIRING/` |
| MOVED | `infra/clickhouse/*` | `data/warehouse/_v2_clickhouse/` |
| MOVED | `k8s/*` | `infrastructure/kubernetes/_v2_source/` |
| MOVED | `infra/ansible/*` | `infrastructure/deployment/_v2_ansible/` |
| MOVED | `infra/*` | `infrastructure/_v2_remaining_infra/` |
| MOVED | `docker/*` | `docker/_v2_source/` |
| MOVED | `scripts/*` | `scripts/_v2_source/` |

## Summary

- Moved: 33
- Skipped (conflict): 0
- Missing (source not found): 2

## Manual TODOs Before Phase 0 Is Complete

These require actually reading the code, not blind directory moves.
Recommended: hand these to Claude Code with read access to the repo.

1. **Split `core/api/_v2_backend_src`** into its real homes:
   - Axum router setup, middleware → `core/api/`
   - JWT/WebAuthn/OIDC handlers → `core/authentication/`
   - Intent router → `brain/orchestration/`
   - Safety policy gate → `brain/shujaa/safety/`
   - Tool registry → `registry/tools/`
   - `backend/src/api/agent.rs` (Go daemon metrics handler) → `swarms/control_plane/`
     (the Go monitoring daemon itself is being phased out per Phase 1 —
     confirm with the language cleanup plan before deleting the handler)
   - SQLx connection pooling / PostgreSQL setup → `data/` (warehouse or core, depending on table)

2. **Split `fee/_v2_fee_source`**:
   - PAYE/NSSF/SHA/Housing Levy formulas → `fee/formulas/taxation/` and `fee/formulas/payroll/`
   - Double-entry ledger → `fee/double_entry/` and `core/ledger/`
   - Begin restructuring into compute engines per Phase 2 plan
     (`fee/compute_engines/tax_engine`, `fee/compute_engines/payroll_engine`, etc.)

3. **Split `core/_v2_remaining_core`**:
   - Anything not already covered above — review file by file.

4. **Split `brain/shujaa/_v2_ml_workers`**:
   - FastAPI services for narration/summarization → `brain/shujaa/narration/`
   - Embedding generation → `models/embeddings/`
   - RLM structured analysis → `brain/shujaa/reasoning/`

5. **Split `intelligence/domain_intelligence/_v2_superpacks`**:
   - PyTorch models + train_superpacks.py → distribute into
     `intelligence/domain_intelligence/<relevant domain>/` per superpack

6. **Split `connectors/_v2_ml_integrations`**:
   - Webhook simulators → `platform/api/` (or sandbox area, confirm)
   - Equity JENGA open banking → `connectors/banking/equity_jenga/`
   - WhatsApp dispatcher → `connectors/communication/whatsapp/`
   - ERP hooks (QuickBooks, Xero) → `connectors/erp/quickbooks/` and new `connectors/erp/xero/`

7. **Review `apps/web/_v2_remaining_web` and `apps/mobile/_v2_remaining_mobile`**
   for any shared component libraries that should land in
   `apps/web/shared/` or `apps/mobile/shared/`.

8. **Resolve any CONFLICT entries above** — these mean a destination
   folder already had content (likely a placeholder or earlier partial
   move) and needs manual merging.

9. **`core/validation/_v2_java_validation_service_RETIRING`**:
   keep as reference only while the Rust XML/JSON regulatory schema
   validator is built in `core/validation/`. Delete once the Rust
   replacement passes the same regulatory test vectors.

## Next Steps (Step 3 and 4 — not part of this script)

- Step 3: Fix Cargo.toml workspace members, package.json paths,
  Python import paths, Docker build contexts to point at new locations.
- Step 4: Update .github/workflows/*.yml, k8s manifests, and
  docker-compose files to reference new paths.
- Run full test suite. Fix anything broken by path changes only
  (no logic changes should be needed in Phase 0).
