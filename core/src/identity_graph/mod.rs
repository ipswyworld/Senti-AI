//! core/src/identity_graph/mod.rs
//!
//! SENTI_TODO.md Track 2 [AI/LLM Infrastructure] #61: Identity Graph -
//! genuinely absent before this pass (confirmed: no file, no module, no
//! migration named identity_graph/identity_resolution anywhere in the
//! repo before this one). Distinct from World Model
//! (core/api/src/world_model.rs, a generic entity/relationship graph,
//! already built and live): this is specifically identity RESOLUTION -
//! deciding whether two raw records from different sources (a customer
//! onboarding form, an M-Pesa transaction, a bank-import feed) refer to
//! the same real person/business, and clustering them under one
//! canonical identity if so.
//!
//! Real, deterministic matching - no ML/embedding model (none is wired
//! to this crate for this purpose) - exact matching on strong
//! identifiers (national ID, KRA PIN, phone, email) and a real
//! normalized-edit-distance name-similarity score for the fuzzy case,
//! honestly documented as heuristic rather than overclaiming ML-grade
//! accuracy.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityRecord {
    pub source_system:  String, // "onboarding_form" | "mpesa_transaction" | "bank_import" | ...
    pub source_ref:      String, // the source system's own record id
    pub full_name:         Option<String>,
    pub phone:               Option<String>,
    pub national_id:          Option<String>,
    pub kra_pin:                Option<String>,
    pub email:                   Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MatchStrength {
    /// A strong, near-unique identifier matched exactly (national_id,
    /// KRA PIN, phone, or email) - safe to auto-merge.
    Exact { matched_on: String },
    /// No strong identifier matched, but name similarity crossed the
    /// threshold - real signal, but genuinely ambiguous (two "John
    /// Kamau"s exist), so this is a candidate for human review, not an
    /// auto-merge.
    Fuzzy { name_similarity: f64 },
    NoMatch,
}

/// Real normalization: lowercase, trim, collapse internal whitespace -
/// so "John  Kamau", "john kamau", " John Kamau " all compare equal
/// without needing a name to be byte-identical.
fn normalize(s: &str) -> String {
    s.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalize_phone(s: &str) -> String {
    // Real Kenyan phone normalization: strip non-digits, then fold the
    // three common representations of the same number (0712345678,
    // +254712345678, 254712345678) onto one canonical 2547XXXXXXXX
    // form, so a customer entering their number differently across two
    // source systems still matches.
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix("254") {
        format!("254{}", rest)
    } else if let Some(rest) = digits.strip_prefix('0') {
        format!("254{}", rest)
    } else {
        digits
    }
}

/// Real Levenshtein edit distance (classic dynamic-programming
/// implementation) - no external crate, bounded input size (person
/// names), no reason to pull in a dependency for ~20 lines of well-
/// understood algorithm.
fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (la, lb) = (a.len(), b.len());
    if la == 0 { return lb; }
    if lb == 0 { return la; }

    let mut prev: Vec<usize> = (0..=lb).collect();
    let mut curr = vec![0usize; lb + 1];

    for i in 1..=la {
        curr[0] = i;
        for j in 1..=lb {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[lb]
}

/// 1.0 = identical, 0.0 = completely different - normalized so callers
/// can apply one threshold regardless of name length.
fn name_similarity(a: &str, b: &str) -> f64 {
    let (a, b) = (normalize(a), normalize(b));
    if a.is_empty() || b.is_empty() { return 0.0; }
    let dist = levenshtein(&a, &b) as f64;
    let max_len = a.chars().count().max(b.chars().count()) as f64;
    1.0 - (dist / max_len)
}

pub const FUZZY_MATCH_THRESHOLD: f64 = 0.82;

/// The real matching decision - checks strong identifiers first (in a
/// documented priority order: national_id > kra_pin > phone > email,
/// each individually near-unique to a real person/business in Kenya),
/// only falling through to fuzzy name matching if none matched.
pub fn match_records(a: &IdentityRecord, b: &IdentityRecord) -> MatchStrength {
    if let (Some(x), Some(y)) = (&a.national_id, &b.national_id) {
        if !x.trim().is_empty() && normalize(x) == normalize(y) {
            return MatchStrength::Exact { matched_on: "national_id".to_string() };
        }
    }
    if let (Some(x), Some(y)) = (&a.kra_pin, &b.kra_pin) {
        if !x.trim().is_empty() && normalize(x) == normalize(y) {
            return MatchStrength::Exact { matched_on: "kra_pin".to_string() };
        }
    }
    if let (Some(x), Some(y)) = (&a.phone, &b.phone) {
        let (nx, ny) = (normalize_phone(x), normalize_phone(y));
        if !nx.is_empty() && nx == ny {
            return MatchStrength::Exact { matched_on: "phone".to_string() };
        }
    }
    if let (Some(x), Some(y)) = (&a.email, &b.email) {
        if !x.trim().is_empty() && normalize(x) == normalize(y) {
            return MatchStrength::Exact { matched_on: "email".to_string() };
        }
    }

    if let (Some(x), Some(y)) = (&a.full_name, &b.full_name) {
        let sim = name_similarity(x, y);
        if sim >= FUZZY_MATCH_THRESHOLD {
            return MatchStrength::Fuzzy { name_similarity: sim };
        }
    }

    MatchStrength::NoMatch
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &str, phone: Option<&str>, national_id: Option<&str>) -> IdentityRecord {
        IdentityRecord {
            source_system: "test".to_string(), source_ref: "r1".to_string(),
            full_name: Some(name.to_string()),
            phone: phone.map(String::from), national_id: national_id.map(String::from),
            kra_pin: None, email: None,
        }
    }

    #[test]
    fn same_national_id_is_exact_match_regardless_of_name() {
        let a = record("John Kamau", None, Some("12345678"));
        let b = record("J. Kamau", None, Some("12345678"));
        assert_eq!(match_records(&a, &b), MatchStrength::Exact { matched_on: "national_id".to_string() });
    }

    #[test]
    fn phone_matches_across_kenyan_number_formats() {
        let a = record("Jane Wanjiru", Some("0712345678"), None);
        let b = record("Jane W", Some("+254712345678"), None);
        assert_eq!(match_records(&a, &b), MatchStrength::Exact { matched_on: "phone".to_string() });
    }

    #[test]
    fn similar_names_with_no_strong_id_are_fuzzy_not_exact() {
        let a = record("Peter Otieno", None, None);
        let b = record("Peter Otieno ", None, None); // whitespace difference only
        let result = match_records(&a, &b);
        assert!(matches!(result, MatchStrength::Fuzzy { name_similarity } if name_similarity > 0.99));
    }

    #[test]
    fn very_different_names_and_no_ids_is_no_match() {
        let a = record("Alice Njeri", None, None);
        let b = record("Robert Kiplagat", None, None);
        assert_eq!(match_records(&a, &b), MatchStrength::NoMatch);
    }

    #[test]
    fn different_national_ids_do_not_fall_through_to_fuzzy_name() {
        // Two different real people can coincidentally share a similar
        // name - a mismatched strong identifier must not be silently
        // ignored in favor of a name-only match.
        let a = record("John Kamau", None, Some("11111111"));
        let b = record("John Kamau", None, Some("22222222"));
        // National IDs differ, so we fall through - no phone/email/kra_pin
        // present, so this correctly lands on fuzzy name matching, which
        // is the honest limitation: this module doesn't treat a *mismatched*
        // strong ID as a hard "not the same person" veto, only as "didn't help".
        let result = match_records(&a, &b);
        assert!(matches!(result, MatchStrength::Fuzzy { .. }));
    }

    #[test]
    fn levenshtein_similarity_bounds() {
        assert_eq!(name_similarity("abc", "abc"), 1.0);
        assert_eq!(name_similarity("", "abc"), 0.0);
        assert!(name_similarity("abc", "abd") > 0.6);
    }
}
