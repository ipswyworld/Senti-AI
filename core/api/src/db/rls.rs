// core/api/src/db/rls.rs
//
// P0-A (audit 2026-12-08): database row-level security, transaction-scoped.
//
// The tenant policies in the migrations read `current_tenant_id()` = current_setting('app.tenant_id'). This module
// is the only place that sets it, and it only ever sets it INSIDE a transaction with set_config(..., TRUE), so the
// setting ends with the transaction and a pooled connection can never carry one customer's tenant into the next
// request. The previous RlsConnection set it at session level (FALSE) and its Drop only logged, so a reused
// connection kept the previous tenant; it had no callers and is removed.
//
// Staged rollout (owner decision 2026-12-08):
//   1. (this change) tenant-scoped queries go through `begin_tenant_tx` on `AppState::pg_app`. pg_app connects as
//      the restricted `app_user` role when DATABASE_URL_APP is set; until then it is the same pool as `pg` (the
//      owner role, which bypasses RLS), so behaviour is unchanged and every handler's WHERE tenant_id still applies.
//   2. (separate, explicit step) set DATABASE_URL_APP, apply FORCE ROW LEVEL SECURITY to the tenant tables, and
//      move the remaining handlers over. tests/security/rls_isolation.py proves the policies as app_user.

use sqlx::{PgPool, Postgres, Transaction};

/// Begin a transaction with the caller's tenant, user and role set for the policies. Commit (or drop to roll back)
/// when done; the settings vanish with the transaction.
pub async fn begin_tenant_tx(
    pool: &PgPool,
    tenant_id: &str,
    user_id: &str,
    role: &str,
) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "SELECT set_config('app.tenant_id', $1, TRUE), \
                set_config('app.user_id',   $2, TRUE), \
                set_config('app.role',      $3, TRUE)",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(role)
    .execute(&mut *tx)
    .await?;
    Ok(tx)
}
