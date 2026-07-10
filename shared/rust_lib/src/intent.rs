//! shared/rust_lib/src/intent.rs
//!
//! Reads shared/schemas/intent.json (source of truth: fee/src/types.rs's
//! `Intent` enum). For a crate that already depends on `fee` directly,
//! the real enum is the better choice - this module exists for a crate
//! that only needs to validate a name/category, not pull in fee's full
//! computation engine as a dependency just to check a string.

use once_cell::sync::Lazy;
use serde::Deserialize;
use thiserror::Error;

const INTENT_SCHEMA_JSON: &str = include_str!("../../schemas/intent.json");

#[derive(Debug, Deserialize)]
struct IntentSchemaFile {
    intents: Vec<IntentEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct IntentEntry {
    pub name:          String,
    pub requires_fee:  bool,
    pub category:      String,
}

static SCHEMA: Lazy<IntentSchemaFile> = Lazy::new(|| {
    serde_json::from_str(INTENT_SCHEMA_JSON)
        .expect("shared/schemas/intent.json is malformed - this is a build-time invariant, \
                 the file is embedded at compile time so a parse failure here means the \
                 committed JSON itself is broken, not a runtime condition to handle gracefully")
});

#[derive(Debug, Error)]
pub enum IntentError {
    #[error("unknown intent '{0}' - not present in shared/schemas/intent.json")]
    UnknownIntent(String),
}

pub fn all_intents() -> &'static [IntentEntry] {
    &SCHEMA.intents
}

pub fn is_valid_intent(name: &str) -> bool {
    SCHEMA.intents.iter().any(|i| i.name == name)
}

/// Mirrors Python's requires_fee() - returns an error for an unknown
/// name rather than a default bool, since that distinction matters for
/// routing (same rationale as the Python docstring for this function).
pub fn requires_fee(name: &str) -> Result<bool, IntentError> {
    SCHEMA.intents.iter()
        .find(|i| i.name == name)
        .map(|i| i.requires_fee)
        .ok_or_else(|| IntentError::UnknownIntent(name.to_string()))
}

pub fn intents_by_category(category: &str) -> Vec<&'static IntentEntry> {
    SCHEMA.intents.iter().filter(|i| i.category == category).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_loads_and_has_entries() {
        assert!(!all_intents().is_empty(), "intent.json should have at least one intent");
    }

    #[test]
    fn known_intent_from_schema_is_valid() {
        // CheckTaxVat is a real entry confirmed present in the committed
        // shared/schemas/intent.json - a lightweight anti-regression
        // check, not asserting the full list (which changes over time).
        assert!(is_valid_intent("CheckTaxVat"));
        assert!(requires_fee("CheckTaxVat").unwrap());
    }

    #[test]
    fn unknown_intent_is_invalid_and_errors() {
        assert!(!is_valid_intent("ThisIntentDoesNotExist"));
        assert!(matches!(requires_fee("ThisIntentDoesNotExist"), Err(IntentError::UnknownIntent(_))));
    }
}
