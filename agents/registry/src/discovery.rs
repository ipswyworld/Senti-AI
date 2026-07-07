// agents/registry/src/discovery.rs
// Discovery trait definition and AgentRegistry implementation

use crate::registry::AgentRegistry;
use crate::metadata::AgentMetadata;
use crate::errors::RegistryError;
use uuid::Uuid;
use async_trait::async_trait;

#[async_trait]
pub trait Discovery {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<AgentMetadata>, RegistryError>;
    async fn find_by_name(&self, name: &str) -> Result<Vec<AgentMetadata>, RegistryError>;
    async fn find_by_category(&self, category: &str) -> Result<Vec<AgentMetadata>, RegistryError>;
    async fn find_by_swarm(&self, swarm: &str) -> Result<Vec<AgentMetadata>, RegistryError>;
    async fn find_by_capability(&self, capability: &str) -> Result<Vec<AgentMetadata>, RegistryError>;
}

#[async_trait]
impl Discovery for AgentRegistry {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<AgentMetadata>, RegistryError> {
        Ok(self.agents.get(&id).map(|entry| entry.value().clone()))
    }

    async fn find_by_name(&self, name: &str) -> Result<Vec<AgentMetadata>, RegistryError> {
        let mut results = Vec::new();
        for entry in self.agents.iter() {
            if entry.name == name {
                results.push(entry.value().clone());
            }
        }
        Ok(results)
    }

    async fn find_by_category(&self, category: &str) -> Result<Vec<AgentMetadata>, RegistryError> {
        let mut results = Vec::new();
        for entry in self.agents.iter() {
            if entry.category == category {
                results.push(entry.value().clone());
            }
        }
        Ok(results)
    }

    async fn find_by_swarm(&self, swarm: &str) -> Result<Vec<AgentMetadata>, RegistryError> {
        let mut results = Vec::new();
        for entry in self.agents.iter() {
            if entry.swarm == swarm {
                results.push(entry.value().clone());
            }
        }
        Ok(results)
    }

    async fn find_by_capability(&self, _capability: &str) -> Result<Vec<AgentMetadata>, RegistryError> {
        // Capabilities matching helper logic
        Ok(vec![])
    }
}
