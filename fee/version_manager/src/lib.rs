use chrono::NaiveDate;
use senti_fee_engine::Jurisdiction;

pub struct VersionRange {
    pub version: &'static str,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

pub fn select_rule_version(jurisdiction: Jurisdiction, date: NaiveDate) -> &'static str {
    // Safe: 2025-01-01 and 2024-01-01 are hardcoded, always-valid calendar dates.
    let start_2025 = NaiveDate::from_ymd_opt(2025, 1, 1).expect("2025-01-01 is a valid calendar date");
    let start_2024 = NaiveDate::from_ymd_opt(2024, 1, 1).expect("2024-01-01 is a valid calendar date");

    match jurisdiction {
        Jurisdiction::Kenya => {
            if date >= start_2025 {
                "2025"
            } else if date >= start_2024 {
                "2024"
            } else {
                "2023"
            }
        }
        _ => "1.0.0",
    }
}
