// agents/runtime/src/loader.rs
// AgentLoader loads, registers, and resolves agent dependencies

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LoaderError {
    #[error("Agent {0} not found")]
    AgentNotFound(String),
    #[error("Circular dependency detected for agent {0}")]
    CircularDependency(String),
    #[error("Missing dependency {dep} for agent {agent}")]
    MissingDependency { agent: String, dep: String },
}

#[derive(Debug, Clone)]
pub struct AgentRegistration {
    pub agent_id: String,
    pub dependencies: Vec<String>,
    pub initialized: bool,
}

#[derive(Debug, Default)]
struct LoaderState {
    registrations: HashMap<String, AgentRegistration>,
}

#[derive(Debug, Clone)]
pub struct AgentLoader {
    state: Arc<Mutex<LoaderState>>,
}

impl AgentLoader {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(LoaderState::default())),
        }
    }

    pub fn register_agent(&self, agent_id: &str, dependencies: Vec<String>) {
        let mut state = self.state.lock().expect("LoaderState mutex poisoned by a prior panicking holder");
        state.registrations.insert(agent_id.to_string(), AgentRegistration {
            agent_id: agent_id.to_string(),
            dependencies,
            initialized: false,
        });
    }

    pub fn resolve_dependencies(&self, agent_id: &str) -> Result<Vec<String>, LoaderError> {
        let state = self.state.lock().expect("LoaderState mutex poisoned by a prior panicking holder");
        let mut order = Vec::new();
        let mut visited = HashSet::new();
        let mut temp_mark = HashSet::new();

        self.resolve_dfs(agent_id, &state.registrations, &mut visited, &mut temp_mark, &mut order)?;
        Ok(order)
    }

    fn resolve_dfs(
        &self,
        node: &str,
        registrations: &HashMap<String, AgentRegistration>,
        visited: &mut HashSet<String>,
        temp_mark: &mut HashSet<String>,
        order: &mut Vec<String>,
    ) -> Result<(), LoaderError> {
        if temp_mark.contains(node) {
            return Err(LoaderError::CircularDependency(node.to_string()));
        }

        if !visited.contains(node) {
            temp_mark.insert(node.to_string());

            let reg = registrations.get(node)
                .ok_or_else(|| LoaderError::AgentNotFound(node.to_string()))?;

            for dep in &reg.dependencies {
                if !registrations.contains_key(dep) {
                    return Err(LoaderError::MissingDependency {
                        agent: node.to_string(),
                        dep: dep.clone(),
                    });
                }
                self.resolve_dfs(dep, registrations, visited, temp_mark, order)?;
            }

            temp_mark.remove(node);
            visited.insert(node.to_string());
            order.push(node.to_string());
        }

        Ok(())
    }

    pub fn set_initialized(&self, agent_id: &str) -> Result<(), LoaderError> {
        let mut state = self.state.lock().expect("LoaderState mutex poisoned by a prior panicking holder");
        let reg = state.registrations.get_mut(agent_id)
            .ok_or_else(|| LoaderError::AgentNotFound(agent_id.to_string()))?;
        reg.initialized = true;
        Ok(())
    }
}
