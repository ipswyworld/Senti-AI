// swarms/control_plane/src/resource_allocator.rs
// ResourceAllocator and ScalingPolicy definitions

use crate::errors::SwarmControlError;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingPolicy {
    pub min_agents:       u32,
    pub max_agents:       u32,
    pub cpu_threshold:    f32,
    pub memory_threshold: f32,
}

pub struct ResourceAllocator;

impl ResourceAllocator {
    pub fn new() -> Self {
        Self
    }

    pub fn allocate_cpu(&self, swarm_id: &str, cores: u32) -> Result<(), SwarmControlError> {
        tracing::info!("Allocated {} CPU cores to swarm {}", cores, swarm_id);
        Ok(())
    }

    pub fn allocate_gpu(&self, swarm_id: &str, percent: f32) -> Result<(), SwarmControlError> {
        tracing::info!("Allocated {}% GPU to swarm {}", percent, swarm_id);
        Ok(())
    }

    pub fn allocate_worker(&self, swarm_id: &str, worker_role: &str) -> Result<(), SwarmControlError> {
        tracing::info!("Allocated worker role {} to swarm {}", worker_role, swarm_id);
        Ok(())
    }

    pub fn allocate_tool(&self, swarm_id: &str, tool_slug: &str) -> Result<(), SwarmControlError> {
        tracing::info!("Allocated tool slug {} to swarm {}", tool_slug, swarm_id);
        Ok(())
    }

    pub fn allocate_queue(&self, swarm_id: &str, queue_type: &str) -> Result<(), SwarmControlError> {
        tracing::info!("Allocated queue type {} to swarm {}", queue_type, swarm_id);
        Ok(())
    }

    pub fn allocate_memory(&self, swarm_id: &str, megabytes: u64) -> Result<(), SwarmControlError> {
        tracing::info!("Allocated {} MB memory to swarm {}", megabytes, swarm_id);
        Ok(())
    }
}
