# senti_ml/business/data_lineage_engine.py

import uuid, logging
from datetime import datetime, timezone
from typing import Optional
import asyncpg

logger = logging.getLogger("business.data_lineage")


class DataLineageEngine:
    """
    Data lineage tracking engine.
    Handles: logging data lineage trails (origins, transformations, outputs)
    and fetching traces for compliance and audit requirements.
    """

    def __init__(self, db: asyncpg.Pool):
        self.db = db

    async def record_lineage(
        self,
        tenant_id: str,
        data: dict,
        created_by: Optional[str] = None,
    ) -> dict:
        lineage_id = str(uuid.uuid4())
        
        async with self.db.acquire() as conn:
            row = await conn.fetchrow(
                """INSERT INTO data_lineage
                   (lineage_id, tenant_id, source_type, source_id, source_name, source_ts,
                    transform_type, transform_desc, formula_used, output_type, output_id,
                    output_name, quality_score, confidence_pct, is_verified, verified_by, verified_at, created_by)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
                   RETURNING lineage_id, output_id, created_at""",
                uuid.UUID(lineage_id), tenant_id,
                data.get("source_type"), data.get("source_id"), data.get("source_name"),
                data.get("source_ts"), data.get("transform_type"), data.get("transform_desc"),
                data.get("formula_used"), data.get("output_type"), data.get("output_id"),
                data.get("output_name"),
                float(data["quality_score"]) if data.get("quality_score") is not None else None,
                float(data["confidence_pct"]) if data.get("confidence_pct") is not None else None,
                data.get("is_verified", False),
                uuid.UUID(data["verified_by"]) if data.get("verified_by") else None,
                data.get("verified_at"),
                uuid.UUID(created_by) if created_by else None,
            )

        return {
            "lineage_id": str(row["lineage_id"]),
            "output_id": row["output_id"],
            "created_at": str(row["created_at"]),
        }

    async def get_lineage_trace(self, tenant_id: str, output_id: str) -> list[dict]:
        rows = await self.db.fetch(
            """SELECT * FROM data_lineage
               WHERE tenant_id = $1 AND output_id = $2
               ORDER BY created_at DESC""",
            tenant_id, output_id,
        )
        return [dict(r) for r in rows]
