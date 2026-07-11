// swarms/governance/src/validation.rs
//
// Layer 10: was `pub struct PolicyValidator;` with no methods
// (confirmed directly). Real: schema-level validation of a Policy
// record's own fields — catches a malformed/incomplete Policy before
// it ever reaches enforcement.rs's real evaluation.

use crate::policy::Policy;

#[derive(Debug, Clone, PartialEq)]
pub struct ValidationIssue(pub String);

pub struct PolicyValidator;

impl PolicyValidator {
    pub fn validate(policy: &Policy) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        if policy.id.trim().is_empty() {
            issues.push(ValidationIssue("policy id is empty".to_string()));
        }
        if policy.name.trim().is_empty() {
            issues.push(ValidationIssue("policy name is empty".to_string()));
        }
        if policy.version.trim().is_empty() {
            issues.push(ValidationIssue("policy version is empty".to_string()));
        } else if !policy.version.contains('.') {
            issues.push(ValidationIssue(format!("policy version '{}' is not in dotted form", policy.version)));
        }
        issues
    }

    pub fn is_valid(policy: &Policy) -> bool {
        Self::validate(policy).is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_real_well_formed_policy_is_valid() {
        let policy = Policy { id: "p1".into(), name: "no-deletes".into(), version: "1.0".into(), enabled: true };
        assert!(PolicyValidator::is_valid(&policy));
    }

    #[test]
    fn a_real_empty_name_is_really_flagged() {
        let policy = Policy { id: "p1".into(), name: "".into(), version: "1.0".into(), enabled: true };
        let issues = PolicyValidator::validate(&policy);
        assert!(issues.iter().any(|i| i.0.contains("name")));
    }

    #[test]
    fn a_non_dotted_version_is_really_flagged() {
        let policy = Policy { id: "p1".into(), name: "n".into(), version: "one".into(), enabled: true };
        assert!(!PolicyValidator::is_valid(&policy));
    }
}
