// core/api/src/adapters/finance_lakehouse_sink.rs
//
// Track 2 [Data/Analytics] #2: Finance Data Lakehouse. Reads posted
// journal lines from Postgres's real double-entry ledger
// (gl_journal_entries + gl_journal_lines, migrations/
// 20250100000012_extended_sentibusiness.sql) and syncs them into
// ClickHouse's senti_olap.gl_transactions_fact (data/warehouse/clickhouse/
// finance_lakehouse.sql) - an ETL sink, mirroring the shape of
// adapters/olap_sink.rs's ClickhouseAuditSink but for financial ledger
// data instead of operational telemetry, since the two are genuinely
// different data with different retention (7yr vs 2yr) and different
// consumers (finance analytics vs platform ops dashboards).

use chrono::NaiveDate;
use clickhouse::{Client as ClickhouseClient, Row};
use serde::Serialize;
use sqlx::PgPool;
use crate::error::AppError;

// The `clickhouse` crate (0.11) only ships a `serde::time::date` helper
// (for the `time` crate's `Date`), not a `chrono` one - `clickhouse::
// serde::chrono::date` doesn't exist in this version, despite the rest
// of this codebase using chrono everywhere. Rather than pull in a second
// date-handling crate just for this one field, this mirrors the same
// wire format clickhouse::serde::time::date uses (ClickHouse's `Date` =
// u16 days since the Unix epoch, verified by reading that module's real
// serialize() directly) for chrono::NaiveDate instead.
mod chrono_date_ch {
    use chrono::NaiveDate;
    use serde::{Serialize, Serializer, de::Error as _};

    pub fn serialize<S>(date: &NaiveDate, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid epoch date");
        let days = (*date - epoch).num_days();
        u16::try_from(days)
            .map_err(|_| serde::ser::Error::custom(format!("{date} cannot be represented as ClickHouse Date")))?
            .serialize(serializer)
    }

    #[allow(dead_code)]
    pub fn deserialize<'de, D>(deserializer: D) -> Result<NaiveDate, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let days: u16 = serde::Deserialize::deserialize(deserializer)?;
        let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).expect("valid epoch date");
        epoch.checked_add_signed(chrono::Duration::days(i64::from(days)))
            .ok_or_else(|| D::Error::custom("date out of range"))
    }
}

#[derive(Debug, Clone, Serialize, Row)]
pub struct GlTransactionFactRow {
    pub line_id:      String,
    pub journal_id:   String,
    pub tenant_id:    String,
    #[serde(with = "chrono_date_ch")]
    pub date:         NaiveDate,
    pub period:        String,
    pub source:        String,
    pub account_id:    String,
    pub account_name:  String,
    pub account_type:  String,
    pub debit:         f64,
    pub credit:        f64,
    pub currency:      String,
    pub cost_center:   String,
    pub project_code:  String,
    pub status:        String,
    pub synced_at:     u64, // epoch ms, matching ClickhouseEvent's own timestamp convention
}

pub struct FinanceLakehouseSink {
    client: ClickhouseClient,
}

impl FinanceLakehouseSink {
    pub fn new(url: &str) -> Self {
        let client = ClickhouseClient::default().with_url(url).with_database("senti_olap");
        Self { client }
    }

    /// Pulls every journal line posted since `since` (exclusive) for
    /// `tenant_id` from Postgres and writes it into the ClickHouse fact
    /// table - incremental sync via a watermark timestamp, not a full
    /// reload every run, since gl_journal_entries can be large and this
    /// is meant to run on a schedule (same shape as
    /// compliance::retention's background loop).
    pub async fn sync_tenant(
        &self,
        pg: &PgPool,
        tenant_id: &str,
        since: chrono::DateTime<chrono::Utc>,
    ) -> Result<usize, AppError> {
        let rows = sqlx::query!(
            r#"SELECT
                   l.line_id, l.journal_id, e.tenant_id, e.date, e.period, e.source,
                   l.account_id, a.name as account_name, a.account_type,
                   l.debit, l.credit, e.currency, l.cost_center, l.project_code, e.status
               FROM gl_journal_lines l
               JOIN gl_journal_entries e ON e.journal_id = l.journal_id
               JOIN gl_accounts a        ON a.account_id = l.account_id
               WHERE e.tenant_id = $1 AND e.created_at > $2
               ORDER BY e.created_at"#,
            tenant_id, since,
        )
        .fetch_all(pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

        if rows.is_empty() {
            return Ok(0);
        }

        let now_ms = chrono::Utc::now().timestamp_millis() as u64;
        let mut insert = self.client.insert("gl_transactions_fact")
            .map_err(|e| AppError::Internal(format!("ClickHouse insert init failed: {}", e)))?;

        let count = rows.len();
        for r in rows {
            let fact = GlTransactionFactRow {
                line_id:     r.line_id.to_string(),
                journal_id:  r.journal_id.to_string(),
                tenant_id:   r.tenant_id,
                date:        r.date,
                period:      r.period,
                source:      r.source,
                account_id:  r.account_id.to_string(),
                account_name: r.account_name,
                account_type: r.account_type,
                debit:       r.debit.to_string().parse().unwrap_or(0.0),
                credit:      r.credit.to_string().parse().unwrap_or(0.0),
                currency:    r.currency,
                cost_center: r.cost_center.unwrap_or_default(),
                project_code: r.project_code.unwrap_or_default(),
                status:      r.status,
                synced_at:   now_ms,
            };
            insert.write(&fact).await
                .map_err(|e| AppError::Internal(format!("ClickHouse row write failed: {}", e)))?;
        }

        insert.end().await
            .map_err(|e| AppError::Internal(format!("ClickHouse insert commit failed: {}", e)))?;

        Ok(count)
    }

    /// Sync every distinct tenant with posted activity since `since` -
    /// the actual scheduled-job entry point.
    pub async fn sync_all_tenants(
        &self,
        pg: &PgPool,
        since: chrono::DateTime<chrono::Utc>,
    ) -> Result<usize, AppError> {
        let tenants = sqlx::query!(
            r#"SELECT DISTINCT tenant_id FROM gl_journal_entries WHERE created_at > $1"#,
            since,
        )
        .fetch_all(pg)
        .await
        .map_err(|e: sqlx::Error| AppError::Internal(e.to_string()))?;

        let mut total = 0;
        for row in tenants {
            // Isolate one tenant's sync failure from aborting the whole
            // run - same resilience pattern health::check_all_active_connections
            // already established for a batch-of-independent-units sweep.
            match self.sync_tenant(pg, &row.tenant_id, since).await {
                Ok(n) => total += n,
                Err(e) => tracing::error!("finance lakehouse sync failed for tenant {}: {}", row.tenant_id, e),
            }
        }
        Ok(total)
    }
}
