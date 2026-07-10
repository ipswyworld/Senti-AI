//! runtime/src/scheduler.rs
//!
//! Fleet-level dispatch: given an incoming request for `agent_role`,
//! decide whether it gets an available pooled slot now, gets queued
//! because the pool is at capacity, or is rejected outright because the
//! tenant is over its resource quota. Distinct from
//! senti_agent_runtime::AgentScheduler, which schedules *tasks within* a
//! single already-running agent's own execution loop - this layer
//! decides whether an agent instance gets handed out at all, and reuses
//! AgentScheduler's own priority queue (ScheduledTask/TaskPriority) as
//! the real backing store for requests that must wait, rather than
//! inventing a second queue type.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use senti_agent_runtime::{AgentScheduler, ScheduledTask, TaskPriority, SchedulingType};

use crate::pool_manager::{AgentPoolManager, PoolError};
use crate::resource_manager::{FleetResourceManager, QuotaError};

#[derive(Debug, Clone)]
pub struct DispatchRequest {
    pub agent_role:   String,
    pub tenant_id:     String,
    pub priority:       TaskPriority,
    pub command:         String,
    pub payload:          serde_json::Value,
}

#[derive(Debug, PartialEq)]
pub enum DispatchDecision {
    /// A pooled slot was borrowed immediately - `slot_id` identifies it
    /// for the caller to later reset_and_return via AgentPoolManager.
    Assigned { slot_id: Uuid },
    /// Pool at capacity - request was pushed onto this role's real
    /// AgentScheduler priority queue; caller should poll/subscribe for
    /// a slot to free up rather than treat this as failure.
    Queued { task_id: Uuid, queue_position: usize },
    /// Tenant is over its concurrency quota - a real rejection, not
    /// backpressure; the caller (not the fleet) decides whether to
    /// retry later.
    RejectedOverQuota { tenant_id: String, reason: String },
}

/// One AgentScheduler (real priority task queue) per agent_role, backing
/// the Queued path above.
#[derive(Clone)]
pub struct FleetScheduler {
    pool:        AgentPoolManager,
    resources:    FleetResourceManager,
    role_queues:   Arc<Mutex<HashMap<String, AgentScheduler>>>,
}

impl FleetScheduler {
    pub fn new(pool: AgentPoolManager, resources: FleetResourceManager) -> Self {
        Self { pool, resources, role_queues: Arc::new(Mutex::new(HashMap::new())) }
    }

    fn queue_for(&self, agent_role: &str) -> AgentScheduler {
        let mut queues = self.role_queues.lock().expect("scheduler mutex poisoned");
        queues.entry(agent_role.to_string()).or_insert_with(AgentScheduler::new).clone()
    }

    /// The real dispatch decision - checks tenant quota first (a
    /// resource-exhausted tenant shouldn't consume pool capacity or
    /// queue slots meant for tenants within budget), then attempts an
    /// immediate pool borrow, then falls back to queuing.
    pub fn dispatch(&self, req: DispatchRequest) -> Result<DispatchDecision, PoolError> {
        if let Err(QuotaError::OverQuota { tenant_id, limit, in_use }) =
            self.resources.check_and_reserve(&req.tenant_id)
        {
            return Ok(DispatchDecision::RejectedOverQuota {
                tenant_id: tenant_id.clone(),
                reason: format!("tenant '{tenant_id}' has {in_use} instances in use, limit is {limit}"),
            });
        }

        match self.pool.borrow(&req.agent_role) {
            Ok(slot_id) => Ok(DispatchDecision::Assigned { slot_id }),
            Err(PoolError::AtCapacity(_, _)) => {
                self.resources.release(&req.tenant_id);
                let queue = self.queue_for(&req.agent_role);
                let task = ScheduledTask {
                    task_id: Uuid::new_v4(),
                    mission_id: Uuid::new_v4(),
                    priority: req.priority,
                    scheduling_type: SchedulingType::Immediate,
                    agent_role: req.agent_role,
                    command: req.command,
                    payload: req.payload,
                };
                let task_id = task.task_id;
                queue.schedule_task(task);
                Ok(DispatchDecision::Queued { task_id, queue_position: queue.queue_len() })
            }
            Err(e @ PoolError::UnknownRole(_)) => {
                self.resources.release(&req.tenant_id);
                Err(e)
            }
            Err(e) => Err(e),
        }
    }

    /// Called after a slot frees up (AgentPoolManager::reset_and_return)
    /// to pull the next-highest-priority queued request for that role,
    /// if any, and hand it a freshly borrowed slot.
    pub fn try_drain_queue(&self, agent_role: &str) -> Option<(ScheduledTask, Uuid)> {
        let queue = self.queue_for(agent_role);
        let task = queue.pop_next_task()?;
        match self.pool.borrow(agent_role) {
            Ok(slot_id) => Some((task, slot_id)),
            Err(_) => {
                // Still at capacity (a concurrent borrow won the race) -
                // put it back rather than dropping the request.
                queue.schedule_task(task);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::*;

    fn req(role: &str, tenant: &str) -> DispatchRequest {
        DispatchRequest {
            agent_role: role.to_string(), tenant_id: tenant.to_string(),
            priority: TaskPriority::Normal, command: "run".to_string(), payload: serde_json::json!({}),
        }
    }

    #[test]
    fn dispatch_assigns_when_capacity_available() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 5);
        let resources = FleetResourceManager::new();
        resources.set_quota("acme_ltd", 10);
        let sched = FleetScheduler::new(pool, resources);

        let decision = sched.dispatch(req("tax_agent", "acme_ltd")).unwrap();
        assert!(matches!(decision, DispatchDecision::Assigned { .. }));
    }

    #[test]
    fn dispatch_queues_when_pool_at_capacity() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 1);
        let resources = FleetResourceManager::new();
        resources.set_quota("acme_ltd", 10);
        let sched = FleetScheduler::new(pool, resources);

        let d1 = sched.dispatch(req("tax_agent", "acme_ltd")).unwrap();
        assert!(matches!(d1, DispatchDecision::Assigned { .. }));

        let d2 = sched.dispatch(req("tax_agent", "acme_ltd")).unwrap();
        assert!(matches!(d2, DispatchDecision::Queued { .. }));
    }

    #[test]
    fn dispatch_rejects_when_tenant_over_quota() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 5);
        let resources = FleetResourceManager::new();
        resources.set_quota("small_biz", 1);
        let sched = FleetScheduler::new(pool, resources);

        let d1 = sched.dispatch(req("tax_agent", "small_biz")).unwrap();
        assert!(matches!(d1, DispatchDecision::Assigned { .. }));

        let d2 = sched.dispatch(req("tax_agent", "small_biz")).unwrap();
        assert!(matches!(d2, DispatchDecision::RejectedOverQuota { .. }));
    }

    #[test]
    fn drain_queue_assigns_next_task_once_capacity_frees() {
        let pool = AgentPoolManager::new();
        pool.register_role("tax_agent", 1);
        let resources = FleetResourceManager::new();
        resources.set_quota("acme_ltd", 10);
        let sched = FleetScheduler::new(pool.clone(), resources);

        let d1 = sched.dispatch(req("tax_agent", "acme_ltd")).unwrap();
        let slot1 = match d1 { DispatchDecision::Assigned { slot_id } => slot_id, _ => panic!("expected Assigned") };
        let d2 = sched.dispatch(req("tax_agent", "acme_ltd")).unwrap();
        assert!(matches!(d2, DispatchDecision::Queued { .. }));

        pool.reset_and_return("tax_agent", slot1).unwrap();
        let drained = sched.try_drain_queue("tax_agent");
        assert!(drained.is_some());
    }
}
