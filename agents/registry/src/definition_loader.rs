// agents/registry/src/definition_loader.rs

use crate::definition::AgentDefinition;
use std::{fs, path::Path, collections::HashMap};
use anyhow::{Result, Context};

pub struct DefinitionLoader;

impl DefinitionLoader {
    /// Loads every *.toml file under `agents_dir/**` (skipping code crates)
    /// into memory as AgentDefinition structs, then registers each
    /// with the AgentRegistry. Called once at control-plane boot.
    pub fn load_all(agents_dir: &Path) -> Result<HashMap<String, AgentDefinition>> {
        let mut out = HashMap::new();
        Self::walk(agents_dir, &mut out)?;
        Ok(out)
    }

    fn walk(dir: &Path, out: &mut HashMap<String, AgentDefinition>) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(dir).with_context(|| format!("reading {:?}", dir))? {
            let entry = entry?;
            let path  = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name == "base" || name == "registry" || name == "runtime" || name == "lifecycle" || name == "monitoring" || name == "security" || name == "shared" || name == "target" || name == ".git" {
                    continue;
                }
                Self::walk(&path, out)?;
            } else if path.extension().map(|e| e == "toml").unwrap_or(false) {
                let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if file_name == "Cargo.toml" {
                    continue;
                }
                let raw: String = fs::read_to_string(&path)
                    .with_context(|| format!("reading {:?}", path))?;
                let def: AgentDefinition = toml::from_str(&raw)
                    .with_context(|| format!("parsing {:?}", path))?;
                out.insert(def.key.clone(), def);
            }
        }
        Ok(())
    }
}
