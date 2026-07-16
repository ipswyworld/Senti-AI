// agents/registry/src/override_loader.rs
//
// Layer 11 (corrected): implements agents/OVERRIDE_LAYER_DESIGN.md's
// "Loader changes needed" section — real code where before there was
// only a design doc.

use crate::override_def::{AgentOverride, OverrideError};
use std::{fs, path::Path, collections::HashMap};
use anyhow::{Result, Context};

#[derive(Debug, thiserror::Error)]
pub enum OverrideLoadError {
    #[error(transparent)]
    Io(#[from] anyhow::Error),
    #[error(transparent)]
    Validation(#[from] OverrideError),
}

pub struct OverrideLoader;

impl OverrideLoader {
    /// Walks `agents_dir/**` for `*.override.toml` files, real-validates
    /// each `TenantOverride` against its target base definition's real
    /// permission scopes (the design doc's narrowing-only invariant),
    /// and returns a map keyed by `base_key` — kept separate from
    /// `DefinitionLoader::load_all`'s `AgentDefinition` map, never
    /// merged into it (same file can't accidentally clobber a base
    /// definition in the same HashMap the way an un-suffixed override
    /// file would have, per the design doc's "why the current loader
    /// can't already do this" section).
    pub fn load_all(
        agents_dir: &Path,
        base_definitions: &HashMap<String, crate::definition::AgentDefinition>,
    ) -> Result<HashMap<String, AgentOverride>, OverrideLoadError> {
        let mut out = HashMap::new();
        Self::walk(agents_dir, &mut out).map_err(OverrideLoadError::Io)?;

        // Real validation pass — reject (don't silently ignore) any
        // override that would widen a base agent's real permissions,
        // exactly as the design doc's safety invariant requires.
        for (base_key, ov) in &out {
            if let Some(base_def) = base_definitions.get(base_key) {
                for tenant_ov in &ov.tenant_overrides {
                    tenant_ov.validate_against_base(base_key, &base_def.permissions.scopes)?;
                }
            }
            // A base_key with no matching base definition is left as a
            // real, honest orphaned-override state — the caller
            // (hydration) will simply never find it looked up, rather
            // than this loader guessing whether that's an error.
        }

        Ok(out)
    }

    fn walk(dir: &Path, out: &mut HashMap<String, AgentOverride>) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }
        for entry in fs::read_dir(dir).with_context(|| format!("reading {:?}", dir))? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name == "base" || name == "registry" || name == "runtime" || name == "lifecycle" || name == "monitoring" || name == "security" || name == "shared" || name == "target" || name == ".git" {
                    continue;
                }
                Self::walk(&path, out)?;
            } else {
                let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !file_name.ends_with(".override.toml") {
                    continue;
                }
                let raw = fs::read_to_string(&path)
                    .with_context(|| format!("reading {:?}", path))?;
                let ov: AgentOverride = toml::from_str(&raw)
                    .with_context(|| format!("parsing {:?}", path))?;
                out.insert(ov.base_key.clone(), ov);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // Test code - .unwrap() on a known-good fixture is standard and acceptable here.
    #![allow(clippy::unwrap_used)]
    use super::*;
    use std::io::Write;

    #[test]
    fn loads_and_validates_a_real_override_file() {
        let dir = std::env::temp_dir().join(format!("senti_override_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("bookkeeping.override.toml");
        let mut f = fs::File::create(&file_path).unwrap();
        write!(f, r#"
base_key = "accounting.bookkeeping"

[[tenant_overrides]]
tenant_id = "tenant-abc"
is_active = false
narrow_permission_scopes = ["accounting"]  # matches AgentDefinition::new_minimal(department="accounting")'s real default scopes: vec![department.to_lowercase()]
"#).unwrap();

        let mut base_defs = HashMap::new();
        base_defs.insert("accounting.bookkeeping".to_string(), crate::definition::AgentDefinition::new_minimal(
            "accounting.bookkeeping", "Bookkeeping Agent",
            crate::definition::AgentCategory::Customer, crate::definition::AgentTemplateKind::Specialist,
            crate::definition::LifecycleMode::MissionBased, "accounting", "Bookkeeping",
        ));

        let result = OverrideLoader::load_all(&dir, &base_defs);
        assert!(result.is_ok());
        let overrides = result.unwrap();
        assert!(overrides.contains_key("accounting.bookkeeping"));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn rejects_an_override_that_widens_permissions() {
        let dir = std::env::temp_dir().join(format!("senti_override_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("bad.override.toml");
        let mut f = fs::File::create(&file_path).unwrap();
        write!(f, r#"
base_key = "accounting.bookkeeping"

[[tenant_overrides]]
tenant_id = "*"
narrow_permission_scopes = ["internal_finance"]
"#).unwrap();

        let mut base_defs = HashMap::new();
        base_defs.insert("accounting.bookkeeping".to_string(), crate::definition::AgentDefinition::new_minimal(
            "accounting.bookkeeping", "Bookkeeping Agent",
            crate::definition::AgentCategory::Customer, crate::definition::AgentTemplateKind::Specialist,
            crate::definition::LifecycleMode::MissionBased, "accounting", "Bookkeeping",
        ));

        let result = OverrideLoader::load_all(&dir, &base_defs);
        assert!(result.is_err());

        fs::remove_dir_all(&dir).ok();
    }
}
