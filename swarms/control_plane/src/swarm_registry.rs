// swarms/control_plane/src/swarm_registry.rs
// SwarmRegistry definition and management functions

use crate::errors::SwarmControlError;
use uuid::Uuid;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub struct SwarmRegistry {
    swarms: Arc<Mutex<HashMap<Uuid, String>>>,
}

impl SwarmRegistry {
    pub fn new() -> Self {
        Self {
            swarms: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn register_swarm(&self, swarm_id: Uuid, meta: &str) -> Result<(), SwarmControlError> {
        let mut map = self.swarms.lock().map_err(|_| SwarmControlError::Internal)?;
        map.insert(swarm_id, meta.to_string());
        tracing::info!("Registered swarm: {}", swarm_id);
        Ok(())
    }

    pub fn lookup_swarm(&self, swarm_id: Uuid) -> Result<Option<String>, SwarmControlError> {
        let map = self.swarms.lock().map_err(|_| SwarmControlError::Internal)?;
        Ok(map.get(&swarm_id).cloned())
    }

    pub fn version_swarm(&self, swarm_id: Uuid, version: &str) -> Result<(), SwarmControlError> {
        tracing::info!("Version swarm {} set to {}", swarm_id, version);
        Ok(())
    }

    pub fn archive_swarm(&self, swarm_id: Uuid) -> Result<(), SwarmControlError> {
        tracing::info!("Archived swarm: {}", swarm_id);
        Ok(())
    }

    pub fn remove_swarm(&self, swarm_id: Uuid) -> Result<(), SwarmControlError> {
        let mut map = self.swarms.lock().map_err(|_| SwarmControlError::Internal)?;
        map.remove(&swarm_id);
        tracing::info!("Removed swarm: {}", swarm_id);
        Ok(())
    }
}
