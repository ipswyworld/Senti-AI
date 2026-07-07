# NOTE: Naive time call here. Refactor to use Senti centralized platform clock when migrating to Rust.
# senti_ml/platform/data_lineage.py
# Data lineage tracking for institutional outputs

import uuid, logging
from datetime import datetime, timezone
from typing import Optional
try:
    from platform.chronos import Chronos
except (ImportError, ModuleNotFoundError):
    try:
        from senti_ml.platform.chronos import Chronos
    except (ImportError, ModuleNotFoundError):
        from models.senti_ml.platform.chronos import Chronos
import asyncpg

logger = logging.getLogger("platform.lineage")


class DataLineageService:
    """
    Data lineage tracking for institutional-grade auditability.
    Records: source → transformation → output chain for all financial data.
    Required for: regulatory reporting, audit, data quality assurance.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def record(
        self,
        tenant_id:      str,
        source_type:    str,   # market_data|erp_sync|bank_import|manual|ocr|api|fee_engine
        output_type:    str,   # report|dashboard|document|api_response|gl_entry
        output_name:    str,
        source_id:      str = None,
        source_name:    str = None,
        source_ts:      datetime = None,
        transform_type: str = None,
        transform_desc: str = None,
        formula_used:   str = None,
        output_id:      str = None,
        quality_score:  float = None,
        confidence_pct: float = None,
        created_by:     str = None,
    ) -> str:
        lineage_id = str(uuid.uuid4())
        async with self.db.acquire() as conn:
            await conn.execute(
                """INSERT INTO data_lineage
                   (lineage_id, tenant_id, source_type, source_id, source_name, source_ts,
                    transform_type, transform_desc, formula_used,
                    output_type, output_id, output_name,
                    quality_score, confidence_pct, created_by)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)""",
                lineage_id, tenant_id, source_type, source_id, source_name,
                source_ts or Chronos.utc_now(),
                transform_type, transform_desc, formula_used,
                output_type, output_id, output_name,
                quality_score, confidence_pct, created_by,
            )
        return lineage_id

    async def get_lineage(
        self, tenant_id: str, output_id: str = None, output_type: str = None
    ) -> list:
        async with self.db.acquire() as conn:
            conditions = ["tenant_id = $1"]
            params     = [tenant_id]
            if output_id:
                conditions.append("output_id = $2"); params.append(output_id)
            if output_type:
                conditions.append(f"output_type = ${len(params)+1}"); params.append(output_type)

            rows = await conn.fetch(
                f"""SELECT * FROM data_lineage WHERE {' AND '.join(conditions)}
                    ORDER BY created_at DESC LIMIT 100""",
                *params,
            )
        return [dict(r) for r in rows]

    async def trace_report(self, tenant_id: str, report_id: str) -> dict:
        """Trace a financial report back through all data sources."""
        lineage = await self.get_lineage(tenant_id, output_id=report_id)
        return {
            "report_id":   report_id,
            "tenant_id":   tenant_id,
            "data_chain":  lineage,
            "source_count":len(set(l["source_type"] for l in lineage)),
            "sources":     list(set(l.get("source_name","") for l in lineage if l.get("source_name"))),
            "generated_at":Chronos.utc_now().isoformat(),
        }
