//! Which rule version is in force for a jurisdiction on a date.
//!
//! The rule packs and the selection logic live in `senti_fee_jurisdiction` (fee/jurisdictions); this crate is the
//! version-facing view of them, so there is a single implementation. It used to hardcode "2025"/"2024"/"2023" for
//! Kenya and "1.0.0" for everyone else, regardless of what rules actually existed.

use chrono::NaiveDate;
use senti_fee_engine::Jurisdiction;
pub use senti_fee_jurisdiction::RuleSelectError;

/// One version of a jurisdiction's rules and the dates it is in force (end inclusive; None = still in force).
#[derive(Debug, Clone, PartialEq)]
pub struct VersionRange {
    pub version: String,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

/// Every version held for `jurisdiction`, oldest first.
pub fn versions(jurisdiction: Jurisdiction) -> Result<Vec<VersionRange>, RuleSelectError> {
    Ok(senti_fee_jurisdiction::rule_versions(jurisdiction)?
        .into_iter()
        .map(|p| VersionRange { start_date: p.valid_from_date(), end_date: p.valid_to_date(), version: p.version })
        .collect())
}

/// The id of the rule version in force on `date` (e.g. "KE-2024-12-27"), or NO_RULE.
pub fn select_rule_version(jurisdiction: Jurisdiction, date: NaiveDate) -> Result<String, RuleSelectError> {
    senti_fee_jurisdiction::select_pack(jurisdiction, date).map(|p| p.version)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn selects_by_date_and_refuses_outside_every_version() {
        let d = |s| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        assert_eq!(select_rule_version(Jurisdiction::Kenya, d("2025-06-01")).unwrap(), "KE-2025-02-01");
        assert_eq!(select_rule_version(Jurisdiction::Kenya, d("2024-03-19")).unwrap(), "KE-2024-03-19");
        assert!(matches!(select_rule_version(Jurisdiction::Kenya, d("2020-01-01")), Err(RuleSelectError::NoRule { .. })));
        let v = versions(Jurisdiction::Kenya).unwrap();
        assert_eq!(v.len(), 6);
        assert!(v.last().unwrap().end_date.is_none());
    }
}
