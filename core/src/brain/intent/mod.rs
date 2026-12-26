pub mod patterns;
pub mod keywords;
pub mod language;
pub mod gate;
pub mod slots;

// Re-export Intent from types module
// so existing code using brain::intent::Intent still works
pub use crate::types::Intent;

pub fn classify(query: &str) -> Intent {
    let q = query.to_lowercase();
    for (phrases, intent, _) in &*patterns::EXACT_PATTERNS {
        for phrase in phrases {
            // Whole-phrase match: "my tot" must not fire on "my total" (keywords::contains_phrase).
            if keywords::contains_phrase(&q, &phrase.to_lowercase()) {
                return intent.clone();
            }
        }
    }
    keywords::classify(query)
}
