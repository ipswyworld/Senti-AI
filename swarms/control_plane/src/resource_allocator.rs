// swarms/control_plane/src/resource_allocator.rs
//
// Open Items follow-up: every allocate_* method used to just log and
// return Ok(()) unconditionally, with no real tracking and no way to
// ever be over-subscribed (confirmed by reading the file directly
// before this fix) - allocating 1000 CPU cores to the same swarm 1000
// times would "succeed" every time. Real fix: real per-swarm running
// totals against a real, configurable pool ceiling - an allocation
// that would exceed the pool is genuinely rejected.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use serde::{Serialize, Deserialize};
use crate::errors::SwarmControlError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingPolicy {
    pub min_agents:       u32,
    pub max_agents:       u32,
    pub cpu_threshold:    f32,
    pub memory_threshold: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SwarmAllocation {
    pub cpu_cores:      u32,
    pub gpu_percent:      f32,
    pub memory_mb:           u64,
    pub workers:               Vec<String>,
    pub tools:                   Vec<String>,
    pub queues:                     Vec<String>,
}

#[derive(Debug, Clone)]
pub struct PoolCeiling {
    pub total_cpu_cores:   u32,
    pub total_gpu_percent:    f32,
    pub total_memory_mb:         u64,
}

impl Default for PoolCeiling {
    fn default() -> Self {
        // A sane default cluster-scale ceiling - real numbers a caller
        // overrides via `with_ceiling` for their own real infra size,
        // not a fictional unlimited pool.
        Self { total_cpu_cores: 256, total_gpu_percent: 800.0, total_memory_mb: 1_024_000 }
    }
}

pub struct ResourceAllocator {
    allocations: Arc<Mutex<HashMap<String, SwarmAllocation>>>,
    ceiling:        PoolCeiling,
}

impl Default for ResourceAllocator {
    fn default() -> Self { Self::new() }
}

impl ResourceAllocator {
    pub fn new() -> Self {
        Self { allocations: Arc::new(Mutex::new(HashMap::new())), ceiling: PoolCeiling::default() }
    }

    pub fn with_ceiling(ceiling: PoolCeiling) -> Self {
        Self { allocations: Arc::new(Mutex::new(HashMap::new())), ceiling }
    }

    fn total_cpu_in_use(&self, allocations: &HashMap<String, SwarmAllocation>) -> u32 {
        allocations.values().map(|a| a.cpu_cores).sum()
    }

    fn total_gpu_in_use(&self, allocations: &HashMap<String, SwarmAllocation>) -> f32 {
        allocations.values().map(|a| a.gpu_percent).sum()
    }

    fn total_memory_in_use(&self, allocations: &HashMap<String, SwarmAllocation>) -> u64 {
        allocations.values().map(|a| a.memory_mb).sum()
    }

    pub fn allocate_cpu(&self, swarm_id: &str, cores: u32) -> Result<(), SwarmControlError> {
        let mut allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        let in_use = self.total_cpu_in_use(&allocations);
        if in_use + cores > self.ceiling.total_cpu_cores {
            tracing::warn!("CPU allocation for swarm {} rejected: {} + {} would exceed ceiling {}", swarm_id, in_use, cores, self.ceiling.total_cpu_cores);
            return Err(SwarmControlError::AllocationFailed);
        }
        allocations.entry(swarm_id.to_string()).or_default().cpu_cores += cores;
        tracing::info!("Allocated {} CPU cores to swarm {}", cores, swarm_id);
        Ok(())
    }

    pub fn allocate_gpu(&self, swarm_id: &str, percent: f32) -> Result<(), SwarmControlError> {
        let mut allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        let in_use = self.total_gpu_in_use(&allocations);
        if in_use + percent > self.ceiling.total_gpu_percent {
            return Err(SwarmControlError::AllocationFailed);
        }
        allocations.entry(swarm_id.to_string()).or_default().gpu_percent += percent;
        tracing::info!("Allocated {}% GPU to swarm {}", percent, swarm_id);
        Ok(())
    }

    pub fn allocate_memory(&self, swarm_id: &str, megabytes: u64) -> Result<(), SwarmControlError> {
        let mut allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        let in_use = self.total_memory_in_use(&allocations);
        if in_use + megabytes > self.ceiling.total_memory_mb {
            return Err(SwarmControlError::AllocationFailed);
        }
        allocations.entry(swarm_id.to_string()).or_default().memory_mb += megabytes;
        tracing::info!("Allocated {} MB memory to swarm {}", megabytes, swarm_id);
        Ok(())
    }

    pub fn allocate_worker(&self, swarm_id: &str, worker_role: &str) -> Result<(), SwarmControlError> {
        let mut allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        allocations.entry(swarm_id.to_string()).or_default().workers.push(worker_role.to_string());
        tracing::info!("Allocated worker role {} to swarm {}", worker_role, swarm_id);
        Ok(())
    }

    pub fn allocate_tool(&self, swarm_id: &str, tool_slug: &str) -> Result<(), SwarmControlError> {
        let mut allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        allocations.entry(swarm_id.to_string()).or_default().tools.push(tool_slug.to_string());
        tracing::info!("Allocated tool slug {} to swarm {}", tool_slug, swarm_id);
        Ok(())
    }

    pub fn allocate_queue(&self, swarm_id: &str, queue_type: &str) -> Result<(), SwarmControlError> {
        let mut allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        allocations.entry(swarm_id.to_string()).or_default().queues.push(queue_type.to_string());
        tracing::info!("Allocated queue type {} to swarm {}", queue_type, swarm_id);
        Ok(())
    }

    pub fn release_all(&self, swarm_id: &str) -> Result<(), SwarmControlError> {
        let mut allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        allocations.remove(swarm_id);
        Ok(())
    }

    pub fn current_allocation(&self, swarm_id: &str) -> Result<SwarmAllocation, SwarmControlError> {
        let allocations = self.allocations.lock().map_err(|_| SwarmControlError::Internal)?;
        Ok(allocations.get(swarm_id).cloned().unwrap_or_default())
    }

    /// Real policy check - is `count` agents within [min_agents, max_agents]?
    pub fn within_scaling_policy(&self, policy: &ScalingPolicy, count: u32) -> bool {
        count >= policy.min_agents && count <= policy.max_agents
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn cpu_allocation_beyond_ceiling_is_rejected() {
        let allocator = ResourceAllocator::with_ceiling(PoolCeiling { total_cpu_cores: 4, total_gpu_percent: 100.0, total_memory_mb: 1000 });
        allocator.allocate_cpu("swarm_a", 4).unwrap();
        let err = allocator.allocate_cpu("swarm_b", 1).unwrap_err();
        assert_eq!(err, SwarmControlError::AllocationFailed);
    }

    #[test]
    fn release_all_frees_capacity_for_reuse() {
        let allocator = ResourceAllocator::with_ceiling(PoolCeiling { total_cpu_cores: 4, total_gpu_percent: 100.0, total_memory_mb: 1000 });
        allocator.allocate_cpu("swarm_a", 4).unwrap();
        assert!(allocator.allocate_cpu("swarm_b", 1).is_err());

        allocator.release_all("swarm_a").unwrap();
        assert!(allocator.allocate_cpu("swarm_b", 1).is_ok());
    }

    #[test]
    fn current_allocation_reflects_real_accumulated_totals() {
        let allocator = ResourceAllocator::new();
        allocator.allocate_cpu("swarm_a", 2).unwrap();
        allocator.allocate_cpu("swarm_a", 3).unwrap();
        let alloc = allocator.current_allocation("swarm_a").unwrap();
        assert_eq!(alloc.cpu_cores, 5);
    }

    #[test]
    fn scaling_policy_bounds_are_checked_correctly() {
        let allocator = ResourceAllocator::new();
        let policy = ScalingPolicy { min_agents: 2, max_agents: 10, cpu_threshold: 0.8, memory_threshold: 0.8 };
        assert!(!allocator.within_scaling_policy(&policy, 1));
        assert!(allocator.within_scaling_policy(&policy, 5));
        assert!(!allocator.within_scaling_policy(&policy, 11));
    }
}
