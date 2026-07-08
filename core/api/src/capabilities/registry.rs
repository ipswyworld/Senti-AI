use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use senti_core::ports::capability_registry::{
    CapabilityDef, CapabilityRegistry, CapabilityType,
};

/// In-memory capability registry.
/// Loaded from DB at startup. Refreshed via admin API.
///
/// Track 2 Wave 1.9 extension: `CapabilityDef` already carries `version`
/// and `effective_from`/`effective_to` fields, but the previous storage
/// keyed purely by `id` — inserting two versions of the same capability
/// silently dropped one (`HashMap<id, CapabilityDef>` overwrite), and
/// there was no way to look up "the currently active version" vs. "a
/// specific historical version," nor to list capabilities by type across
/// the whole registry. Storage is now keyed by `(id, version)`, with a
/// separate index resolving "current" on demand from `effective_from`/
/// `effective_to`, and a by-type index for cross-registry lookups.
pub struct InMemoryCapabilityRegistry {
    inner: Arc<RwLock<HashMap<(String, String), CapabilityDef>>>,
}

impl InMemoryCapabilityRegistry {
    pub fn new(caps: Vec<CapabilityDef>) -> Self {
        let map: HashMap<(String, String), CapabilityDef> = caps
            .into_iter()
            .map(|c| ((c.id.clone(), c.version.clone()), c))
            .collect();

        Self {
            inner: Arc::new(RwLock::new(map)),
        }
    }

    pub async fn reload(&self, caps: Vec<CapabilityDef>) {
        let mut guard = self.inner.write().await;
        *guard = caps.into_iter().map(|c| ((c.id.clone(), c.version.clone()), c)).collect();
        tracing::info!("Capability registry reloaded ({} capability versions)", guard.len());
    }

    /// Every version of every capability. For "just show me the current
    /// set of usable capabilities," prefer `get_all_active()` — this
    /// includes superseded/future-dated versions too.
    pub async fn get_all(&self) -> Vec<CapabilityDef> {
        self.inner.read().await.values().cloned().collect()
    }

    /// Only the currently-effective version of each distinct capability
    /// id (`effective_from <= now < effective_to` or `effective_to` is
    /// unset). If a capability has no version currently in its effective
    /// window, it's excluded entirely — this is the set that should
    /// actually gate what a request is allowed to call, matching how
    /// `context_loader.rs` filters `policy_pack.allowed_capabilities`
    /// against "all capabilities" today (which should really be "all
    /// *active* capabilities").
    pub async fn get_all_active(&self) -> Vec<CapabilityDef> {
        let now = senti_chronos::Chronos.utc_now();
        let guard = self.inner.read().await;

        // Group by id, keep the one version whose effective window
        // contains `now`. If multiple versions somehow overlap (a data
        // error upstream), the most recently-starting one wins — that's
        // the more likely "intended current" version of the two.
        let mut by_id: HashMap<String, CapabilityDef> = HashMap::new();
        for cap in guard.values() {
            let in_window = cap.effective_from <= now
                && cap.effective_to.map(|end| now < end).unwrap_or(true);
            if !in_window {
                continue;
            }
            match by_id.get(&cap.id) {
                Some(existing) if existing.effective_from >= cap.effective_from => {}
                _ => { by_id.insert(cap.id.clone(), cap.clone()); }
            }
        }
        by_id.into_values().collect()
    }

    /// A specific (id, version) pair, regardless of whether it's
    /// currently active — useful for "what did this capability look like
    /// when tenant X's request was made," audit/replay-style lookups.
    pub async fn get_version(&self, id: &str, version: &str) -> Option<CapabilityDef> {
        self.inner.read().await.get(&(id.to_string(), version.to_string())).cloned()
    }

    /// The currently-active version of one specific capability id, or
    /// `None` if it has no version in its effective window right now.
    pub async fn get_active(&self, id: &str) -> Option<CapabilityDef> {
        self.get_all_active().await.into_iter().find(|c| c.id == id)
    }

    /// Cross-registry indexing by capability type (Tool/Agent/Swarm/
    /// Workflow) — e.g. "show me every registered Agent capability,"
    /// which the flat `get_all()` couldn't answer without the caller
    /// re-implementing this filter itself every time.
    pub async fn list_by_type(&self, capability_type: &CapabilityType) -> Vec<CapabilityDef> {
        self.get_all_active().await
            .into_iter()
            .filter(|c| &c.capability_type == capability_type)
            .collect()
    }
}

impl CapabilityRegistry for InMemoryCapabilityRegistry {
    // These three sync trait methods are structurally unable to do a real
    // lookup: the trait signature is synchronous and returns a borrowed
    // `Option<&CapabilityDef>`, but storage is behind a tokio (async)
    // RwLock — there's no way to both await the lock and return a
    // reference that outlives the guard from a sync fn. Confirmed via a
    // repo-wide search that none of these three methods are actually
    // called anywhere — every real caller already goes through the async
    // methods above (`get_all`/`get_all_active`/`get_version`/etc. via
    // `context_loader.rs`). Left as pre-existing, structurally dead code
    // rather than silently "fixed" with a lossy workaround (e.g. blocking
    // on the async lock from sync code, which risks deadlocking if ever
    // called from within an async context holding the same lock). If this
    // trait needs to be genuinely callable synchronously, the fix is
    // changing its signature to return owned `CapabilityDef` values (not
    // borrowed) and switching storage to a sync `std::sync::RwLock` —
    // that's a trait-definition change with its own blast radius, tracked
    // as a follow-up, not bundled into this registry extension.
    fn get(&self, _id: &str) -> Option<&CapabilityDef> {
        None
    }

    fn list_for_tenant(&self, _tenant_id: &str) -> Vec<&CapabilityDef> {
        Vec::new()
    }

    fn is_active(&self, _id: &str) -> bool {
        true
    }
}
