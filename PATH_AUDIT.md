# Path Audit — Stale References to Old V2 Locations

Generated: 2026-06-30T09:53:06Z

Each section below lists files that still reference an old path.
These need a manual fix (or Claude Code with file read access) to
point at the new location instead.

## References to `backend`

```
./core/api/Cargo.toml:2:name    = "backend"
./infrastructure/prometheus/prometheus.yml:6:  - job_name: 'senti_backend'
```

## References to `core/fee`

_None found._

## References to `senti_mcp`

```
./connectors/ai/mcp/client/Cargo.toml:2:name    = "senti_mcp"
```

## References to `senti-sdk-rs`

_None found._

## References to `senti_ml`

```
./.github/workflows/ci.yml:41:          pip-audit -r models/senti_ml/requirements.txt --format json > /tmp/pip-audit.json
./.github/workflows/ci.yml:173:          pip install -r models/senti_ml/requirements.txt pytest pytest-asyncio
./.github/workflows/ci.yml:175:          pytest models/senti_ml/ -v --tb=short 2>&1 | tee /tmp/python-test.log
./docker-compose.yml:177:      dockerfile: models/senti_ml/Dockerfile.fee       # distinct Dockerfile for fee engine
./docker-compose.yml:204:      dockerfile: models/senti_ml/Dockerfile.worker    # was missing - now exists
./docker-compose.yml:236:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:244:      ENTRYPOINT_MODULE: "senti_ml.currency.main"
./docker-compose.yml:261:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:269:      ENTRYPOINT_MODULE: "senti_ml.mpesa.main"
./docker-compose.yml:286:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:294:      ENTRYPOINT_MODULE: "senti_ml.subscriptions.main"
./docker-compose.yml:310:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:319:      ENTRYPOINT_MODULE: "senti_ml.scheduled_jobs.main"
./docker-compose.yml:337:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:346:      ENTRYPOINT_MODULE: "senti_ml.markets.markets_main"
./docker-compose.yml:363:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:371:      ENTRYPOINT_MODULE: "senti_ml.bank_import.main"
./docker-compose.yml:387:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:395:      ENTRYPOINT_MODULE: "senti_ml.erp.main"
./docker-compose.yml:412:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:419:      ENTRYPOINT_MODULE: "senti_ml.docgen.main"
./docker-compose.yml:435:      dockerfile: models/senti_ml/Dockerfile.worker
./docker-compose.yml:443:      ENTRYPOINT_MODULE: "senti_ml.business.main"
./infrastructure/prometheus/prometheus.yml:11:  - job_name: 'senti_ml_workers'
./models/senti_ml/pyproject.toml:2:name    = "senti_ml"
```

## References to `senti-sdk-py`

_None found._

## References to `web/personal`

```
./package.json:6:    "apps/web/personal",
./package.json:27:    "build:personal": "npm run build --workspace=apps/web/personal",
```

## References to `web/business`

```
./package.json:7:    "apps/web/business",
./package.json:28:    "build:business": "npm run build --workspace=apps/web/business",
```

## References to `web/institutional`

```
./package.json:8:    "apps/web/institutional",
./package.json:29:    "build:institutional": "npm run build --workspace=apps/web/institutional",
```

## References to `web/developer`

```
./package.json:9:    "apps/web/developer_portal",
./package.json:30:    "build:developer-portal": "npm run build --workspace=apps/web/developer_portal",
```

## References to `web/marketplace`

```
./package.json:10:    "apps/web/marketplace",
./package.json:31:    "build:marketplace": "npm run build --workspace=apps/web/marketplace",
```

## References to `web/superadmin`

_None found._

## References to `web/landing`

```
./package.json:11:    "apps/web/landing",
```

## References to `mobile/senti_personal`

_None found._

## References to `mobile/senti_business`

_None found._

## References to `senti-excel-addin`

_None found._

## References to `senti-sheets-addin`

_None found._

## References to `senti-sdk-ts`

_None found._

## References to `senti-sdk-go`

_None found._

## References to `validation-service`

```
./.github/workflows/ci.yml:86:          - validation-service
./.github/workflows/ci.yml:211:                     bank-import validation-service; do
./core/validation/java_validation_service/src/main/resources/application.yml:5:    key-store:           /etc/senti/pki/certs/senti-validation-service/keystore.p12
./core/validation/java_validation_service/src/main/resources/application.yml:14:    name: senti-validation-service
./infrastructure/kubernetes/deployments/validation-service.yaml:4:  name: validation-service
./infrastructure/kubernetes/deployments/validation-service.yaml:7:    app: validation-service
./infrastructure/kubernetes/deployments/validation-service.yaml:13:      app: validation-service
./infrastructure/kubernetes/deployments/validation-service.yaml:17:        app: validation-service
./infrastructure/kubernetes/deployments/validation-service.yaml:20:        - name: validation-service
./infrastructure/kubernetes/deployments/validation-service.yaml:21:          image: gcr.io/senti-prod/validation-service:latest
./infrastructure/kubernetes/services/validation-service.yaml:4:  name: validation-service-svc
./infrastructure/kubernetes/services/validation-service.yaml:8:    app: validation-service
```

## References to `infra/clickhouse`

_None found._

## References to `infra/ansible`

_None found._

## References to `k8s`

_None found._

## Remaining _v2_ Holding Folders

These were created by 02_migrate_code.sh as safe landing spots for
code that needs manual splitting. None should remain once Phase 0
is fully complete.

_None remaining. Good — all manual splits are done._

## Summary

- Total stale path references found: 51
- Remaining _v2_ holding folders: 0
0

## How to Use This Report

1. Work through each section above. For every file listed, open it
   and update the path to its new location per MIGRATION_LOG.md.
2. Re-run this script after fixes to confirm the count drops to 0.
3. Once both totals above are 0, attempt a full build:
   - `cargo build --workspace`
   - `npm install && npm run build` (or pnpm/yarn equivalent) in each web app
   - `pip install -r requirements.txt` in each Python service
   - `docker compose build`
4. Fix any remaining compile/import errors. These should be path-only
   fixes — no logic should need to change in Phase 0.
