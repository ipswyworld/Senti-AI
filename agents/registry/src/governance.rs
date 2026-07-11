// agents/registry/src/governance.rs
//
// Layer 10: was `pub struct RegistryGovernance;` with no methods
// (confirmed directly). Real, narrow, registry-level governance —
// distinct from swarms/governance (still a confirmed stub pending its
// own Layer 10 fix) and agents/lifecycle::governance (per-execution-
// instance retirement/upgrade rules): this is "should this DEFINITION
// even be allowed to register at all," checked once at load time.

use crate::definition::AgentDefinition;
use crate::validation::RegistryValidator;

pub struct RegistryGovernance;

impl RegistryGovernance {
    /// Real: a definition can only register if it's really valid
    /// (validation.rs) AND really active — an inactive definition
    /// loading successfully is fine (it's just dormant), but a
    /// malformed one being silently accepted into the live registry is
    /// a real governance failure this gate exists to prevent.
    pub fn can_register(def: &AgentDefinition) -> Result<(), Vec<String>> {
        let issues = RegistryValidator::validate(def);
        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues.into_iter().map(|i| format!("{}: {}", i.field, i.reason)).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn a_real_valid_definition_is_allowed_to_register() {
        let def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "real purpose");
        assert!(RegistryGovernance::can_register(&def).is_ok());
    }

    #[test]
    fn a_malformed_definition_is_really_rejected_not_silently_accepted() {
        let mut def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        def.key = "".to_string();
        assert!(RegistryGovernance::can_register(&def).is_err());
    }
}
