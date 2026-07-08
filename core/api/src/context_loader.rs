use uuid::Uuid; // touched to invalidate cache
use senti_core::self_model::{
    meta_state::{LoadedContext, TenantSnapshot, UserTier},
    operating_mode::OperatingMode,
};
use crate::AppState;
use crate::error::AppError;
use sqlx::Row;

pub async fn load_context(
    user_hash: &str,
    tenant_id: Option<&str>,
    thread_id: Option<Uuid>,
    mode: OperatingMode,
    state: &AppState,
) -> Result<LoadedContext, AppError> {
    // Query user tier from users table
    let user_row = sqlx::query("SELECT tier FROM users WHERE user_hash = $1")
        .bind(user_hash)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(format!("Database error loading user: {}", e)))?;

    let user_tier = match user_row {
        Some(row) => {
            let tier_str: String = row.try_get("tier")
                .map_err(|e| AppError::Internal(e.to_string()))?;
            match tier_str.as_str() {
                "business"      => UserTier::Business,
                "institutional" => UserTier::Institutional,
                _               => UserTier::Personal,
            }
        }
        None => UserTier::Personal,
    };

    // Load TenantSnapshot if tenant_id is provided
    let tenant = if let Some(tid) = tenant_id {
        let tenant_row = sqlx::query(
            "SELECT tenant_id, name, product_name FROM tenants WHERE tenant_id = $1 AND is_active = true"
        )
        .bind(tid)
        .fetch_optional(&state.pg)
        .await
        .map_err(|e| AppError::Internal(format!("Database error loading tenant: {}", e)))?;

        match tenant_row {
            Some(r) => {
                let tenant_id: String = r.try_get("tenant_id")
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                let name: String = r.try_get("name")
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                let product_name: String = r.try_get("product_name")
                    .map_err(|e| AppError::Internal(e.to_string()))?;
                Some(TenantSnapshot {
                    tenant_id,
                    name,
                    product_name,
                })
            }
            None => None,
        }
    } else {
        None
    };

    // Load PolicyPackSnapshot from Real Policy Store
    let policy_pack = if let Some(ref t) = tenant {
        crate::policy::store::load_tenant_policy(&t.tenant_id, &state.pg).await
    } else {
        crate::policy::store::get_default_policy_by_mode(mode.as_str())
    };

    // Load feature flags for tenant
    let feature_flags = if let Some(ref t) = tenant {
        sqlx::query!(
            "SELECT flag_name FROM feature_flags WHERE tenant_id = $1 AND is_enabled = true",
            t.tenant_id
        )
        .fetch_all(&state.pg)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| r.flag_name)
        .collect::<Vec<String>>()
    } else {
        vec![]
    };

    // Filter capabilities list to only allowed ones. Uses get_all_active()
    // (Track 2 Wave 1.9) rather than get_all() so a capability version
    // that's been superseded or isn't effective yet (effective_from in
    // the future, or past its effective_to) never gets offered to a
    // request just because it happens to still be in the registry.
    let all_caps = state.capabilities.get_all_active().await;
    let capabilities = all_caps
        .into_iter()
        .filter(|c| policy_pack.allowed_capabilities.contains(&c.id))
        .collect::<Vec<_>>();

    Ok(LoadedContext {
        user_hash: user_hash.to_string(),
        user_tier,
        tenant,
        policy_pack,
        feature_flags,
        capabilities,
        session_active: true,
        thread_id,
        mode,
        fee_rate_version: 1,
    })
}
