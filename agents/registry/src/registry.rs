// agents/registry/src/registry.rs
// AgentRegistry and Registration trait implementation

use dashmap::DashMap;
use uuid::Uuid;
use async_trait::async_trait;
use std::collections::HashMap;
use crate::metadata::AgentMetadata;
use crate::errors::RegistryError;
use crate::definition::{AgentDefinition, AgentCategory};

pub struct AgentRegistry {
    pub agents: DashMap<Uuid, AgentMetadata>,
    pub definitions: DashMap<String, AgentDefinition>,
}

#[async_trait]
pub trait Registration {
    async fn register(&self, metadata: AgentMetadata) -> Result<(), RegistryError>;
    async fn unregister(&self, agent_id: Uuid) -> Result<(), RegistryError>;
    async fn update(&self, agent_id: Uuid, state: &str) -> Result<(), RegistryError>;
}

#[async_trait]
impl Registration for AgentRegistry {
    async fn register(&self, metadata: AgentMetadata) -> Result<(), RegistryError> {
        self.agents.insert(metadata.id, metadata);
        Ok(())
    }

    async fn unregister(&self, agent_id: Uuid) -> Result<(), RegistryError> {
        self.agents.remove(&agent_id);
        Ok(())
    }

    async fn update(&self, agent_id: Uuid, state: &str) -> Result<(), RegistryError> {
        if let Some(mut entry) = self.agents.get_mut(&agent_id) {
            entry.state = state.to_string();
            Ok(())
        } else {
            Err(RegistryError::NotFound)
        }
    }
}

impl AgentRegistry {
    pub fn new() -> Self {
        Self {
            agents: DashMap::new(),
            definitions: DashMap::new(),
        }
    }

    pub fn from_definitions(definitions: HashMap<String, AgentDefinition>) -> Self {
        let registry = Self::new();
        for (key, def) in definitions {
            registry.definitions.insert(key, def);
        }
        registry
    }

    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }

    pub fn list_by_category(&self, category: AgentCategory) -> Vec<AgentDefinition> {
        self.definitions
            .iter()
            .filter(|r| r.value().category == category)
            .map(|r| r.value().clone())
            .collect()
    }

    pub fn get(&self, key: &str) -> Option<AgentDefinition> {
        self.definitions.get(key).map(|r| r.value().clone())
    }

    pub fn all(&self) -> Vec<AgentDefinition> {
        self.definitions
            .iter()
            .map(|r| r.value().clone())
            .collect()
    }

    pub fn count_by_category(&self, category: AgentCategory) -> usize {
        self.definitions
            .iter()
            .filter(|r| r.value().category == category)
            .count()
    }
}
