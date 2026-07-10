// swarms/memory_sync/src/procedural_memory.rs
//
// Real, scoped over MemoryType::Procedural - named, ordered step lists
// ("how do I do X"), distinguishing behavior: the value is a real
// JSON-serialized Vec<String> of steps, not a bare string, and the
// wrapper does the (de)serialization so callers work with real
// `Vec<String>` rather than hand-parsing JSON themselves.

use crate::errors::MemorySyncError;
use crate::store::MemoryStore;
use crate::types::MemoryType;

#[derive(Clone)]
pub struct ProceduralMemory {
    store: MemoryStore,
}

impl ProceduralMemory {
    pub fn new(store: MemoryStore) -> Self { Self { store } }

    pub fn store_procedure(&self, scope: &str, name: &str, steps: &[String], actor: &str) -> Result<(), MemorySyncError> {
        let value = serde_json::to_string(steps).map_err(|_| MemorySyncError::Internal)?;
        let existing_version = self.store.read(MemoryType::Procedural, scope, name).ok().map(|e| e.version);
        self.store.write(MemoryType::Procedural, scope, name, &value, actor, existing_version)?;
        Ok(())
    }

    pub fn get_procedure(&self, scope: &str, name: &str) -> Result<Vec<String>, MemorySyncError> {
        let entry = self.store.read(MemoryType::Procedural, scope, name)?;
        serde_json::from_str(&entry.value).map_err(|_| MemorySyncError::Internal)
    }

    pub fn list_procedures(&self, scope: &str) -> Result<Vec<String>, MemorySyncError> {
        Ok(self.store.list_scope(MemoryType::Procedural, scope)?.into_iter().map(|(k, _)| k).collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn stores_and_retrieves_ordered_steps() {
        let pm = ProceduralMemory::new(MemoryStore::new());
        let steps = vec!["extract KRA PIN".to_string(), "compute PAYE".to_string(), "generate payslip".to_string()];
        pm.store_procedure("t1", "monthly_payroll", &steps, "a").unwrap();
        let retrieved = pm.get_procedure("t1", "monthly_payroll").unwrap();
        assert_eq!(retrieved, steps);
    }

    #[test]
    fn list_procedures_returns_all_names_in_scope() {
        let pm = ProceduralMemory::new(MemoryStore::new());
        pm.store_procedure("t1", "proc_a", &["step".to_string()], "a").unwrap();
        pm.store_procedure("t1", "proc_b", &["step".to_string()], "a").unwrap();
        let names = pm.list_procedures("t1").unwrap();
        assert_eq!(names.len(), 2);
    }
}
