# senti_ml/integrations/erp/erp_main.py
# Port: 8318 - ERP Integration Engine

import os, json, logging, uuid
from datetime import datetime, timezone
from typing import Optional
import asyncpg
from fastapi import FastAPI, Query, Request, HTTPException
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
from dotenv import load_dotenv

load_dotenv()

from .connectors.zoho_books import ZohoBooksConnector
from .base_connector import ConnectionConfig
from .sync_orchestrator import SyncOrchestrator

logger = logging.getLogger("erp_engine")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

DATABASE_URL  = os.getenv("DATABASE_URL", "")
KAFKA_BROKERS = os.getenv("KAFKA_BROKERS", "localhost:9092")
SENTI_API_URL = os.getenv("SENTI_API_URL", "http://localhost:8000")

app = FastAPI(title="Senti ERP Integration Engine", version="2.0.0")
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_methods=["*"], allow_headers=["*"])

_db: Optional[asyncpg.Pool] = None
_orchestrator: Optional[SyncOrchestrator] = None


@app.on_event("startup")
async def startup():
    global _db, _orchestrator
    if DATABASE_URL:
        _db = await asyncpg.create_pool(DATABASE_URL, min_size=2, max_size=10)
    _orchestrator = SyncOrchestrator(KAFKA_BROKERS, SENTI_API_URL)
    logger.info("ERP Integration Engine started - port 8318")


CONNECTOR_REGISTRY = {
    "zoho":        ZohoBooksConnector,
    "quickbooks":  None,   # QuickBooksConnector (import when ready)
    "sage":        None,
    "odoo":        None,
    "csv":         None,
}


def get_connector(erp_type: str, config: ConnectionConfig) -> Optional[ZohoBooksConnector]:
    cls = CONNECTOR_REGISTRY.get(erp_type)
    return cls(config) if cls else None


async def load_connection(connection_id: str) -> Optional[ConnectionConfig]:
    if not _db: return None
    row = await _db.fetchrow(
        """SELECT connection_id, tenant_id, erp_type, auth_type,
                  access_token, refresh_token, api_key, erp_org_id,
                  sync_modules, conflict_strategy, source_of_truth
           FROM erp_connections WHERE connection_id = $1 AND status = 'active'""",
        uuid.UUID(connection_id),
    )
    if not row: return None
    return ConnectionConfig(
        connection_id     = str(row["connection_id"]),
        tenant_id         = row["tenant_id"],
        erp_type          = row["erp_type"],
        auth_type         = row["auth_type"],
        access_token      = row["access_token"],
        refresh_token     = row["refresh_token"],
        api_key           = row["api_key"],
        erp_org_id        = row["erp_org_id"],
        sync_modules      = list(row["sync_modules"] or []),
        conflict_strategy = row["conflict_strategy"],
        source_of_truth   = row["source_of_truth"],
    )


# -- ENDPOINTS -------------------------------------------------

@app.get("/health")
async def health():
    return {"status": "ok", "engine": "ERP Integration Engine v2", "supported": list(CONNECTOR_REGISTRY)}


@app.get("/erp/auth-url")
async def get_auth_url(
    erp_type:     str = Query(...),
    redirect_uri: str = Query(...),
    state:        str = Query(...),
):
    if erp_type == "zoho":
        return {"auth_url": ZohoBooksConnector.get_auth_url(redirect_uri, state), "erp_type": erp_type}
    raise HTTPException(400, f"Unsupported ERP: {erp_type}")


@app.get("/erp/templates")
async def get_templates(erp_type: str = None, industry: str = None):
    if not _db:
        return {"templates": []}
    conditions = ["TRUE"]
    params     = []
    if erp_type:
        params.append(erp_type)
        conditions.append(f"erp_type = ${len(params)}")
    if industry:
        params.append(industry)
        conditions.append(f"(industry = ${len(params)} OR industry = 'all')")

    rows = await _db.fetch(
        f"SELECT * FROM erp_connector_templates WHERE {' AND '.join(conditions)} ORDER BY is_kenya_optimized DESC",
        *params,
    )
    return {"templates": [dict(r) for r in rows]}


class ConnectRequest(BaseModel):
    tenant_id:        str
    erp_type:         str
    auth_code:        Optional[str]    = None   # OAuth code
    api_key:          Optional[str]    = None   # Direct API key
    redirect_uri:     Optional[str]    = None
    sync_modules:     list[str]        = ["customers", "invoices", "payments"]
    sync_direction:   str              = "bidirectional"
    conflict_strategy:str              = "manual_review"
    template_id:      Optional[str]    = None
    display_name:     Optional[str]    = None


@app.post("/erp/connect")
async def connect_erp(req: ConnectRequest):
    """
    Complete ERP connection setup.
    Called from the no-code wizard after OAuth or API key entry.
    """
    config = ConnectionConfig(
        connection_id     = str(uuid.uuid4()),
        tenant_id         = req.tenant_id,
        erp_type          = req.erp_type,
        auth_type         = "oauth2" if req.auth_code else "api_key",
        access_token      = None,
        refresh_token     = None,
        api_key           = req.api_key,
        erp_org_id        = None,
        sync_modules      = req.sync_modules,
        conflict_strategy = req.conflict_strategy,
    )

    connector = get_connector(req.erp_type, config)
    if not connector:
        raise HTTPException(400, f"ERP type '{req.erp_type}' not yet supported")

    # Exchange OAuth code if present
    if req.auth_code:
        tokens = await connector.authenticate({"code": req.auth_code, "redirect_uri": req.redirect_uri or ""})
        if not tokens.get("access_token"):
            raise HTTPException(400, f"OAuth token exchange failed: {tokens}")
        config.access_token  = tokens.get("access_token")
        config.refresh_token = tokens.get("refresh_token")

    # Test connection
    if not await connector.test_connection():
        raise HTTPException(400, "Connection test failed. Check credentials and try again.")

    # Discover org info
    org_info = await connector.get_org_info()
    config.erp_org_id = str(org_info.get("org_id", ""))

    # Discover schema for mapping engine
    schema = await connector.discover_schema()

    # Persist connection
    if _db:
        await _db.execute(
            """INSERT INTO erp_connections
               (connection_id, tenant_id, erp_type, display_name, status, auth_type,
                access_token, refresh_token, api_key, erp_org_id, erp_org_name, erp_currency,
                sync_direction, sync_modules, conflict_strategy, schema_snapshot)
               VALUES ($1, $2, $3, $4, 'active', $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)""",
            uuid.UUID(config.connection_id), req.tenant_id, req.erp_type,
            req.display_name or f"{req.erp_type.title()} - {org_info.get('name', '')}",
            config.auth_type, config.access_token, config.refresh_token, config.api_key,
            config.erp_org_id, org_info.get("name"), org_info.get("currency", "KES"),
            req.sync_direction, req.sync_modules, req.conflict_strategy, json.dumps(schema),
        )

    return {
        "connection_id": config.connection_id,
        "status":        "active",
        "erp_type":      req.erp_type,
        "org_name":      org_info.get("name"),
        "org_currency":  org_info.get("currency", "KES"),
        "schema":        schema,
        "message":       "Connected successfully. Run initial sync to import your data.",
    }


@app.post("/erp/sync/{connection_id}")
async def trigger_sync(
    connection_id:  str,
    modified_since: Optional[str] = Query(default=None),
    tenant_id:      str = Query(...),
):
    await _require_owned_connection(connection_id, tenant_id)
    config = await load_connection(connection_id)
    if not config:
        raise HTTPException(404, "Connection not found or inactive")

    connector = get_connector(config.erp_type, config)
    if not connector:
        raise HTTPException(400, f"No connector for {config.erp_type}")

    results = await _orchestrator.run_full_sync(
        connector, config.sync_modules, _db, modified_since
    )

    # Update last sync time
    if _db:
        await _db.execute(
            "UPDATE erp_connections SET last_sync_at = NOW(), last_sync_status = 'success', total_records_synced = total_records_synced + $1 WHERE connection_id = $2",
            sum(results["synced"].values()),
            uuid.UUID(connection_id),
        )

    return {"connection_id": connection_id, "sync_results": results}


@app.post("/erp/webhook/{connection_id}")
async def receive_webhook(connection_id: str, request: Request):
    """Receive real-time webhook from ERP. Processes immediately."""
    config = await load_connection(connection_id)
    if not config:
        raise HTTPException(404, "Connection not found")

    connector = get_connector(config.erp_type, config)
    if not connector:
        raise HTTPException(400, f"No connector for {config.erp_type}")

    raw_bytes = await request.body()
    signature = request.headers.get("X-Zoho-Webhook-Signature", "")

    if not await connector.validate_webhook(raw_bytes, signature):
        raise HTTPException(401, "Invalid webhook signature")

    payload   = await request.json()
    processed = await _orchestrator.process_inbound_webhook(connector, payload, _db)
    return {"processed": len(processed), "canonical_ids": processed}


@app.get("/erp/connections")
async def list_connections(tenant_id: str = Query(...)):
    if not _db:
        return {"connections": []}
    rows = await _db.fetch(
        """SELECT connection_id, erp_type, display_name, status, erp_org_name,
                  erp_currency, sync_modules, last_sync_at, last_sync_status,
                  total_records_synced, last_error
           FROM erp_connections WHERE tenant_id = $1 ORDER BY created_at DESC""",
        tenant_id,
    )
    return {"connections": [dict(r) for r in rows]}


@app.get("/erp/connections/{connection_id}/health")
async def connection_health(connection_id: str, tenant_id: str = Query(...)):
    if not _db:
        return {"status": "unknown"}

    conn = await _db.fetchrow(
        "SELECT * FROM erp_connections WHERE connection_id = $1 AND tenant_id = $2",
        uuid.UUID(connection_id), tenant_id,
    )
    if not conn:
        raise HTTPException(404, "Not found")

    conflicts = await _db.fetchval(
        "SELECT COUNT(*) FROM erp_conflicts WHERE connection_id = $1 AND resolved_at IS NULL",
        uuid.UUID(connection_id),
    )
    errors = await _db.fetchval(
        "SELECT COUNT(*) FROM erp_sync_log WHERE connection_id = $1 AND success = FALSE AND created_at > NOW() - INTERVAL '24h'",
        uuid.UUID(connection_id),
    )
    synced_today = await _db.fetchval(
        "SELECT COUNT(*) FROM erp_sync_log WHERE connection_id = $1 AND success = TRUE AND created_at > NOW() - INTERVAL '24h'",
        uuid.UUID(connection_id),
    )

    return {
        "connection_id":    connection_id,
        "status":           conn["status"],
        "erp_type":         conn["erp_type"],
        "org_name":         conn["erp_org_name"],
        "last_sync_at":     conn["last_sync_at"],
        "last_sync_status": conn["last_sync_status"],
        "conflicts_pending":conflicts,
        "errors_24h":       errors,
        "synced_today":     synced_today,
        "total_synced":     conn["total_records_synced"],
    }


@app.get("/erp/conflicts")
async def list_conflicts(
    tenant_id:     str = Query(...),
    connection_id: Optional[str] = Query(default=None),
):
    if not _db:
        return {"conflicts": []}
    if connection_id:
        rows = await _db.fetch(
            "SELECT * FROM erp_conflicts WHERE tenant_id = $1 AND connection_id = $2 AND resolved_at IS NULL ORDER BY created_at DESC",
            tenant_id, uuid.UUID(connection_id),
        )
    else:
        rows = await _db.fetch(
            "SELECT * FROM erp_conflicts WHERE tenant_id = $1 AND resolved_at IS NULL ORDER BY created_at DESC",
            tenant_id,
        )
    return {"conflicts": [dict(r) for r in rows]}


@app.post("/erp/conflicts/{conflict_id}/resolve")
async def resolve_conflict(conflict_id: str, body: dict, tenant_id: str = Query(...)):
    resolution = body.get("resolution", "manual")
    if _db:
        done = await _db.execute(
            "UPDATE erp_conflicts SET resolution = $1, resolved_by = $2, resolved_at = NOW() "
            "WHERE conflict_id = $3 AND tenant_id = $4",
            resolution, body.get("resolved_by", "system"), uuid.UUID(conflict_id), tenant_id,
        )
        if done.endswith(" 0"):
            raise HTTPException(404, "Not found")
    return {"resolved": True, "resolution": resolution}


async def _require_owned_connection(connection_id: str, tenant_id: str) -> None:
    """A-60: by-id ERP routes act only on the caller's own tenant's connection (the gateway pins tenant_id)."""
    if not _db:
        return
    try:
        cid = uuid.UUID(connection_id)
    except ValueError:
        raise HTTPException(404, "Connection not found")
    if not await _db.fetchval("SELECT 1 FROM erp_connections WHERE connection_id = $1 AND tenant_id = $2", cid, tenant_id):
        raise HTTPException(404, "Connection not found or inactive")


@app.get("/erp/canonical/{entity_type}")
async def get_canonical_records(
    entity_type: str,
    tenant_id:   str = Query(...),
    limit:       int = Query(default=50),
):
    if not _db:
        return {"records": []}
    TABLE_MAP = {
        "customers": "canonical_customers",
        "invoices":  "canonical_invoices",
        "payments":  "canonical_payments",
        "accounts":  "canonical_accounts",
    }
    table = TABLE_MAP.get(entity_type)
    if not table:
        raise HTTPException(400, f"Unknown entity type: {entity_type}")
    rows = await _db.fetch(
        f"SELECT * FROM {table} WHERE tenant_id = $1 ORDER BY updated_at DESC LIMIT $2",
        tenant_id, limit,
    )
    return {"records": [dict(r) for r in rows], "count": len(rows)}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8318, log_level="info")
