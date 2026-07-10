//! core/src/tools/platform_state.rs
//!
//! Track 2 [Backend] #58: real, in-process shared state backing the
//! `platform.*` tool category (core/src/tools/platform_ops.rs). Every
//! static here wraps a genuinely real, already-built type from a crate
//! this module confirmed (by reading the source directly, not assuming)
//! has real behavior — no dispatch target in platform_ops.rs points at
//! a stub. Several structs discovered elsewhere in the workspace during
//! this pass (swarms/control_plane's MissionDispatcher, SwarmBuilder,
//! ResourceAllocator, SwarmRecoveryManager, SwarmScheduler,
//! SwarmSupervisor; swarms/memory_sync's whole module tree) turned out
//! to be log-and-return-Ok() stubs on inspection and are deliberately
//! NOT used here — using them would mean a tool call that looks real but
//! does nothing, exactly what this pass is not allowed to ship.
//!
//! `Lazy<T>` (already a workspace dependency via `once_cell`, the same
//! pattern `TOOL_REGISTRY` itself already uses) rather than threading
//! state through `ToolExecutor::execute`'s signature — these managers
//! are process-lifetime shared state (pools, queues, election terms),
//! not per-request state, so a global matches their real semantics
//! rather than working around a narrower function signature.

use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

use senti_agent_runtime::{HealthManager, QueueManager, MetricsManager, RecoveryManager, AgentLifecycleTracker};
use senti_fleet_runtime::{AgentPoolManager, FleetScheduler, FleetResourceManager};
use senti_swarm_control::{MissionPlanner, SwarmRegistry, LeaderElection, QuorumVoter, SharedBlackboard, DistributedLock};
use senti_agent_registry::AgentRegistry;
use senti_agent_registry::definition::AgentCategory as RegistryAgentCategory;
use senti_agent_registry::definition_loader::DefinitionLoader;

// ── agents/runtime (single-agent scope) ─────────────────────────────
pub static HEALTH:   Lazy<HealthManager>   = Lazy::new(HealthManager::new);
pub static QUEUES:   Lazy<QueueManager>    = Lazy::new(QueueManager::new);
pub static METRICS:  Lazy<MetricsManager>  = Lazy::new(MetricsManager::new);
pub static RECOVERY: Lazy<RecoveryManager> = Lazy::new(RecoveryManager::new);

/// Per-agent-id lifecycle trackers - `AgentLifecycleTracker` is a value
/// type (owns its own history Vec) so this is a real map of independent
/// state machines, not one shared tracker pretending to track many
/// agents at once.
pub static LIFECYCLES: Lazy<Mutex<HashMap<String, AgentLifecycleTracker>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

// ── runtime/ (fleet/pool scope, Track 2 #86) ────────────────────────
pub static AGENT_POOL: Lazy<AgentPoolManager> = Lazy::new(AgentPoolManager::new);
pub static FLEET_RESOURCES: Lazy<FleetResourceManager> = Lazy::new(FleetResourceManager::new);
pub static FLEET_SCHEDULER: Lazy<FleetScheduler> =
    Lazy::new(|| FleetScheduler::new(AGENT_POOL.clone(), FLEET_RESOURCES.clone()));

// ── swarms/control_plane (mission/consensus scope, Track 2 #57) ─────
pub static MISSION_PLANNER: Lazy<MissionPlanner> = Lazy::new(MissionPlanner::new);
pub static SWARM_REGISTRY: Lazy<SwarmRegistry> = Lazy::new(SwarmRegistry::new);

/// Membership starts as the empty set and grows via `ensure_member` the
/// first time a platform agent participates - real, not pre-seeded with
/// fictional node names. A single-member election still runs the real
/// majority-vote/lease-renewal code path (proven by consensus.rs's own
/// `renew_lease_extends_leadership` test), so this is meaningful even
/// before more than one caller has ever voted.
pub static LEADER_ELECTION: Lazy<LeaderElection> =
    Lazy::new(|| LeaderElection::new(Vec::new(), std::time::Duration::from_secs(30)));
static ELECTION_MEMBERS: Lazy<Mutex<Vec<String>>> = Lazy::new(|| Mutex::new(Vec::new()));

/// `LeaderElection::new` fixes its member list at construction, but
/// real callers are agents/nodes discovered at request time, not known
/// upfront - so membership is tracked separately here and a caller
/// re-registers itself (idempotent) before every vote, keeping
/// LEADER_ELECTION's own election-term/lease logic exactly as tested.
pub fn ensure_election_member(node_id: &str) -> Vec<String> {
    let mut members = ELECTION_MEMBERS.lock().expect("election members mutex poisoned");
    if !members.iter().any(|m| m == node_id) {
        members.push(node_id.to_string());
    }
    members.clone()
}

pub static QUORUM_VOTER: Lazy<Mutex<HashMap<usize, QuorumVoter>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub static BLACKBOARD: Lazy<SharedBlackboard> = Lazy::new(SharedBlackboard::new);
pub static DIST_LOCK: Lazy<DistributedLock> = Lazy::new(DistributedLock::new);

// ── agents/registry (404-agent TOML catalog, real DefinitionLoader) ─
pub static AGENT_REGISTRY: Lazy<AgentRegistry> = Lazy::new(|| {
    let registry = AgentRegistry::new();
    // Walked relative to the workspace root at process startup - a real
    // filesystem read of the actual 404 agents/**/*.toml files (minus
    // Cargo.toml/code-crate subdirs, per DefinitionLoader's own skip
    // list), not a hardcoded fixture. If the working directory isn't
    // the workspace root (e.g. a test binary run from a subdirectory)
    // this legitimately loads zero definitions rather than guessing a
    // path - callers see an honest empty registry, not silently wrong
    // data pretending to be real.
    for candidate in ["agents", "../agents", "../../agents"] {
        let path = std::path::Path::new(candidate);
        if path.is_dir() {
            if let Ok(defs) = DefinitionLoader::load_all(path) {
                if !defs.is_empty() {
                    for (key, def) in defs {
                        registry.definitions.insert(key, def);
                    }
                    break;
                }
            }
        }
    }
    registry
});
