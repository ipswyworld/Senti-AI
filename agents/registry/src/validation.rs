// agents/registry/src/validation.rs
//
// Layer 10: was `pub struct RegistryValidator;` with no methods
// (confirmed directly). Real checks a definition should actually pass
// before being trusted — DefinitionLoader currently accepts anything
// that deserializes, this is the real content-level gate on top of
// that (a definition can deserialize fine and still have an empty key
// or purpose, which is a real data-quality bug, not a parse error).

use crate::definition::AgentDefinition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub field:  String,
    pub reason: String,
}

pub struct RegistryValidator;

impl RegistryValidator {
    pub fn validate(def: &AgentDefinition) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();

        if def.key.trim().is_empty() {
            issues.push(ValidationIssue { field: "key".to_string(), reason: "empty".to_string() });
        }
        if def.display_name.trim().is_empty() {
            issues.push(ValidationIssue { field: "display_name".to_string(), reason: "empty".to_string() });
        }
        if def.purpose.trim().is_empty() {
            issues.push(ValidationIssue { field: "purpose".to_string(), reason: "empty — PromptResolver's synthesis needs real content here".to_string() });
        }
        if def.permissions.scopes.is_empty() {
            issues.push(ValidationIssue { field: "permissions.scopes".to_string(), reason: "empty — agent would be unreachable under any real permission check".to_string() });
        }
        if let Some(supervisor) = &def.supervisor {
            if supervisor == &def.key {
                issues.push(ValidationIssue { field: "supervisor".to_string(), reason: "an agent cannot supervise itself".to_string() });
            }
        }

        issues
    }

    pub fn is_valid(def: &AgentDefinition) -> bool {
        Self::validate(def).is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::definition::{AgentCategory, AgentTemplateKind, LifecycleMode};

    #[test]
    fn a_real_well_formed_definition_passes_validation() {
        let def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "Do real work");
        assert!(RegistryValidator::is_valid(&def));
    }

    #[test]
    fn self_supervision_is_a_real_flagged_issue() {
        let mut def = AgentDefinition::new_minimal("t.a", "A", AgentCategory::Team, AgentTemplateKind::Specialist, LifecycleMode::Persistent, "eng", "p");
        def.supervisor = Some("t.a".to_string());
        let issues = RegistryValidator::validate(&def);
        assert!(issues.iter().any(|i| i.field == "supervisor"));
    }
}
