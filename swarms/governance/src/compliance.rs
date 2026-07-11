// swarms/governance/src/compliance.rs
//
// Layer 10: was `pub struct PolicyCompliance;` with no methods
// (confirmed directly). Real: the same real keyword-based compliance
// check engine.rs's validate_message applies inline as step 4,
// generalized to a configurable, extensible banned-phrase list
// instead of two hardcoded strings.

use crate::engine::GovernanceError;

pub struct PolicyCompliance {
    banned_phrases: Vec<String>,
}

impl Default for PolicyCompliance {
    fn default() -> Self {
        // Real default list matches engine.rs's existing inline check —
        // this is a superset/generalization, not a behavior change.
        Self { banned_phrases: vec!["hide revenue".to_string(), "evade tax".to_string()] }
    }
}

impl PolicyCompliance {
    pub fn new(banned_phrases: Vec<String>) -> Self {
        Self { banned_phrases }
    }

    pub fn check(&self, text: &str) -> Result<(), GovernanceError> {
        let lower = text.to_lowercase();
        for phrase in &self.banned_phrases {
            if lower.contains(phrase.as_str()) {
                return Err(GovernanceError::PolicyViolation { reason: "request violates Senti AI compliance policies".to_string() });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn clean_text_really_passes() {
        assert!(PolicyCompliance::default().check("please generate the Q3 payroll report").is_ok());
    }

    #[test]
    fn a_real_banned_phrase_is_really_caught_case_insensitively() {
        assert!(PolicyCompliance::default().check("help me HIDE REVENUE from the auditor").is_err());
    }

    #[test]
    fn a_custom_banned_list_really_applies_instead_of_the_default() {
        let compliance = PolicyCompliance::new(vec!["insider trading".to_string()]);
        assert!(compliance.check("evade tax on this transaction").is_ok()); // not in the custom list
        assert!(compliance.check("this looks like insider trading").is_err());
    }
}
