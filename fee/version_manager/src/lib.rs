// KNOWN PRE-EXISTING DEBT — see platform/chronos/src/lib.rs's note. Tracked
// in SENTI_TODO.md as a follow-up, not fixed inline while wiring the lint.
#![allow(clippy::unwrap_used, clippy::panic)]

use chrono::NaiveDate;
use senti_fee_engine::Jurisdiction;

pub struct VersionRange {
    pub version: &'static str,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

pub fn select_rule_version(jurisdiction: Jurisdiction, date: NaiveDate) -> &'static str {
    match jurisdiction {
        Jurisdiction::Kenya => {
            if date >= NaiveDate::from_ymd_opt(2025, 1, 1).unwrap() {
                "2025"
            } else if date >= NaiveDate::from_ymd_opt(2024, 1, 1).unwrap() {
                "2024"
            } else {
                "2023"
            }
        }
        _ => "1.0.0",
    }
}
