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

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Postgres, Transaction};

/// The caller of the request being served, set by rls_context_middleware for the duration of that request.
#[derive(Clone, Debug, Default)]
pub struct TenantScope {
    pub tenant_id: String,
    pub user_id: String,
    pub role: String,
}

tokio::task_local! {
    pub static REQUEST_TENANT: TenantScope;
}

/// Stage 2 (DB_ENFORCE_RLS): pool options that stamp the current request's tenant onto every connection the pool
/// hands out, and clear it when the connection comes back. Every checkout overwrites the setting, so a connection
/// can never carry a previous request's tenant; code outside a request (or in a task spawned from one, which does
/// not inherit the task-local) gets an empty tenant and sees no tenant rows: it fails closed.
pub fn tenant_stamping(options: PgPoolOptions) -> PgPoolOptions {
    options
        .before_acquire(|conn, _meta| {
            Box::pin(async move {
                let scope = REQUEST_TENANT.try_with(|s| s.clone()).unwrap_or_default();
                sqlx::query(
                    "SELECT set_config('app.tenant_id', $1, FALSE), \
                            set_config('app.user_id',   $2, FALSE), \
                            set_config('app.role',      $3, FALSE)",
                )
                .bind(scope.tenant_id)
                .bind(scope.user_id)
                .bind(scope.role)
                .execute(&mut *conn)
                .await?;
                Ok(true)
            })
        })
        .after_release(|conn, _meta| {
            Box::pin(async move {
                sqlx::query(
                    "SELECT set_config('app.tenant_id', '', FALSE), \
                            set_config('app.user_id',   '', FALSE), \
                            set_config('app.role',      '', FALSE)",
                )
                .execute(&mut *conn)
                .await?;
                Ok(true)
            })
        })
}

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
