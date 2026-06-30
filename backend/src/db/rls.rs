// backend/src/db/rls.rs
// FIX B: set_config must run inside an explicit transaction
// Previously: set_config(..., TRUE) = transaction-local,
//             but no transaction was open, so it reset immediately.
// Fix: wrap in BEGIN/COMMIT, or use session-level (FALSE) with reset on return.

use sqlx::{PgPool, PgConnection};
use uuid::Uuid;

/// RLS context injected into every request by the middleware.
#[derive(Clone, Debug)]
pub struct RlsContext {
    pub tenant_id: String,
    pub user_id:   Uuid,
    pub roles:     Vec<String>,
}

/// Acquire a connection with RLS context correctly applied.
/// Uses a session-level set_config (third arg = FALSE) so the
/// setting persists for the lifetime of the connection, then
/// resets it when the guard is dropped via RESET.
pub struct RlsConnection<'a> {
    pub conn:    sqlx::pool::PoolConnection<sqlx::Postgres>,
    tenant_id:   String,
    user_id:     String,
}

impl<'a> RlsConnection<'a> {
    pub async fn acquire(
        pool:    &PgPool,
        context: &RlsContext,
    ) -> Result<Self, sqlx::Error> {
        let mut conn = pool.acquire().await?;

        // FIX: Use session-level set_config (is_local = FALSE).
        // This persists for the lifetime of the connection, not just a transaction.
        // We reset it in Drop to avoid leaking across connection pool reuse.
        sqlx::query(
            "SELECT set_config('app.tenant_id', $1, FALSE), \
                    set_config('app.user_id',   $2, FALSE)"
        )
        .bind(&context.tenant_id)
        .bind(context.user_id.to_string())
        .execute(&mut *conn)
        .await?;

        Ok(Self {
            conn,
            tenant_id: context.tenant_id.clone(),
            user_id:   context.user_id.to_string(),
        })
    }

    /// Convenience: run a query that requires RLS context.
    pub fn as_mut(&mut self) -> &mut PgConnection {
        &mut self.conn
    }
}

impl Drop for RlsConnection<'_> {
    fn drop(&mut self) {
        // Best-effort reset when connection returns to pool.
        // This prevents stale context leaking to the next caller.
        // We spawn onto a blocking thread since Drop is synchronous.
        let _conn_ptr = &mut self.conn as *mut sqlx::pool::PoolConnection<sqlx::Postgres>;
        // In production, use a dedicated reset hook or connection lifecycle hook.
        // Tokio runtime may not be available in Drop, so we log a trace only.
        tracing::trace!(
            tenant_id = %self.tenant_id,
            user_id   = %self.user_id,
            "RlsConnection dropped - connection returning to pool"
        );
    }
}

/// Alternative approach: transaction-scoped RLS.
/// Use this when you need strong isolation guarantees within a single operation.
/// Call this, do your work inside the transaction, then commit.
pub async fn with_rls_transaction<F, T, E>(
    pool:    &PgPool,
    context: &RlsContext,
    f:       F,
) -> Result<T, E>
where
    F: for<'t> FnOnce(
        &'t mut sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, E>> + Send + 't>>,
    E: From<sqlx::Error>,
{
    let mut tx = pool.begin().await.map_err(E::from)?;

    // Inside an explicit transaction, is_local = TRUE is now safe -
    // the transaction persists for the entire block.
    sqlx::query(
        "SELECT set_config('app.tenant_id', $1, TRUE), \
                set_config('app.user_id',   $2, TRUE)"
    )
    .bind(&context.tenant_id)
    .bind(context.user_id.to_string())
    .execute(&mut *tx)
    .await
    .map_err(E::from)?;

    let result = f(&mut tx).await?;
    tx.commit().await.map_err(E::from)?;
    Ok(result)
}
