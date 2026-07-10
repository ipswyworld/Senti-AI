//! runtime/src/resource_manager.rs
//!
//! Real per-tenant concurrency quotas - the CHARTER's "Resource Manager"
//! and "per-tenant isolation, backpressure" pieces. Deliberately distinct
//! from agents/runtime::resources::ResourceManager, which today is a
//! two-line empty marker struct (`pub struct ResourceManager;`) at the
//! single-agent scope - confirmed by reading it directly before writing
//! this, not assumed. This is the fleet-scope implementation the
//! CHARTER actually describes, not a duplicate of that stub.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum QuotaError {
    #[error("tenant '{tenant_id}' over quota: {in_use} in use, limit {limit}")]
    OverQuota { tenant_id: String, limit: usize, in_use: usize },
    #[error("no quota configured for tenant '{0}'")]
    NoQuota(String),
}

#[derive(Debug, Clone, Copy)]
pub struct TenantQuota {
    pub limit:    usize,
    pub in_use:    usize,
}

#[derive(Clone)]
pub struct FleetResourceManager {
    quotas: Arc<Mutex<HashMap<String, TenantQuota>>>,
    /// Tenants with no explicit quota fall back to this rather than
    /// being rejected outright or granted unlimited concurrency - a
    /// deliberate default, not an oversight.
    default_limit: usize,
}

impl Default for FleetResourceManager {
    fn default() -> Self { Self::new() }
}

impl FleetResourceManager {
    pub fn new() -> Self {
        Self { quotas: Arc::new(Mutex::new(HashMap::new())), default_limit: 5 }
    }

    pub fn with_default_limit(default_limit: usize) -> Self {
        Self { quotas: Arc::new(Mutex::new(HashMap::new())), default_limit }
    }

    pub fn set_quota(&self, tenant_id: &str, limit: usize) {
        let mut quotas = self.quotas.lock().expect("resource_manager mutex poisoned");
        quotas.entry(tenant_id.to_string())
            .and_modify(|q| q.limit = limit)
            .or_insert(TenantQuota { limit, in_use: 0 });
    }

    /// Atomically checks and reserves one unit of concurrency for
    /// `tenant_id` - a "check then use" without this being atomic is
    /// exactly the kind of race that lets a bursting tenant blow past
    /// its quota under concurrent requests, so both steps happen under
    /// one lock acquisition.
    pub fn check_and_reserve(&self, tenant_id: &str) -> Result<TenantQuota, QuotaError> {
        let mut quotas = self.quotas.lock().expect("resource_manager mutex poisoned");
        let quota = quotas.entry(tenant_id.to_string())
            .or_insert(TenantQuota { limit: self.default_limit, in_use: 0 });

        if quota.in_use >= quota.limit {
            return Err(QuotaError::OverQuota {
                tenant_id: tenant_id.to_string(), limit: quota.limit, in_use: quota.in_use,
            });
        }
        quota.in_use += 1;
        Ok(*quota)
    }

    pub fn release(&self, tenant_id: &str) {
        let mut quotas = self.quotas.lock().expect("resource_manager mutex poisoned");
        if let Some(q) = quotas.get_mut(tenant_id) {
            q.in_use = q.in_use.saturating_sub(1);
        }
    }

    pub fn quota_for(&self, tenant_id: &str) -> Result<TenantQuota, QuotaError> {
        let quotas = self.quotas.lock().expect("resource_manager mutex poisoned");
        quotas.get(tenant_id).copied().ok_or_else(|| QuotaError::NoQuota(tenant_id.to_string()))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn reserve_beyond_limit_is_rejected() {
        let rm = FleetResourceManager::new();
        rm.set_quota("acme", 2);
        rm.check_and_reserve("acme").unwrap();
        rm.check_and_reserve("acme").unwrap();
        let err = rm.check_and_reserve("acme").unwrap_err();
        assert!(matches!(err, QuotaError::OverQuota { in_use: 2, limit: 2, .. }));
    }

    #[test]
    fn release_frees_capacity_for_next_reserve() {
        let rm = FleetResourceManager::new();
        rm.set_quota("acme", 1);
        rm.check_and_reserve("acme").unwrap();
        assert!(rm.check_and_reserve("acme").is_err());
        rm.release("acme");
        assert!(rm.check_and_reserve("acme").is_ok());
    }

    #[test]
    fn unconfigured_tenant_gets_default_limit_not_unlimited() {
        let rm = FleetResourceManager::with_default_limit(1);
        rm.check_and_reserve("brand_new_tenant").unwrap();
        let err = rm.check_and_reserve("brand_new_tenant").unwrap_err();
        assert!(matches!(err, QuotaError::OverQuota { limit: 1, .. }));
    }
}
