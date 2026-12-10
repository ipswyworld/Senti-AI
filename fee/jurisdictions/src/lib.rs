//! Statutory rule packs, versioned by date.
//!
//! Each jurisdiction has one or more `rules_<effective_from>.json` files. A pack is in force from `effective_from`
//! to `valid_to` inclusive (`valid_to: null` = still in force). `select_pack(jurisdiction, as_of)` returns the one in
//! force on that date, or `RuleSelectError::NoRule` when none is: a date before the earliest version held, or a
//! jurisdiction with no packs. That error is the rule-level refusal; callers must not fall back to another year.
//!
//! The packs are compiled into the binary (`include_str!`), so the engine no longer reads a path on one developer's
//! machine and behaves the same in every container. The Python engine reads the same files
//! (models/senti_ml/tools/formulas/rule_versions.py), so there is one source of truth.

use std::collections::{BTreeMap, HashMap};

use chrono::NaiveDate;
use once_cell::sync::Lazy;
use senti_fee_engine::Jurisdiction;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct PayeBandRule {
    pub from: f64,
    pub to: Option<f64>,
    pub rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct NssfTierRule {
    pub from: f64,
    pub to: f64,
    pub employee_rate: f64,
    pub employer_rate: f64,
}

/// A levy paid by the employer on top of pay (Tanzania SDL, WCF). Recorded, not deducted from the employee.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct EmployerLevy {
    pub name: String,
    pub rate: f64,
    pub base: String,
    #[serde(default)]
    pub condition: String,
}

/// A fixed annual amount by monthly-income band (Uganda Local Service Tax).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct FlatAmountBand {
    pub from: f64,
    pub to: Option<f64>,
    pub annual_amount: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct JurisdictionRules {
    pub paye_bands: Vec<PayeBandRule>,
    pub personal_relief: f64,
    pub nssf_tiers: Vec<NssfTierRule>,
    pub sha_rate: f64,
    /// Statutory minimum monthly contribution (Kenya SHIF: KES 300). 0 where there is none.
    #[serde(default)]
    pub sha_minimum: f64,
    pub housing_levy_rate: f64,
    /// Kenya's affordable housing relief (a credit against PAYE) before 27 Dec 2024. 0 when not applicable.
    #[serde(default)]
    pub housing_levy_relief_rate: f64,
    #[serde(default)]
    pub housing_levy_relief_cap: f64,
    /// Employee contributions taken off gross pay before the PAYE bands are applied: any of "nssf", "shif",
    /// "housing_levy". Kenya: NSSF only until 26 Dec 2024, all three from 27 Dec 2024.
    #[serde(default)]
    pub paye_deductions: Vec<String>,
    pub tot_rate: f64,
    /// Annual gross turnover window in which turnover tax applies (inclusive). 0 / None = not set.
    #[serde(default)]
    pub tot_band_min: f64,
    #[serde(default)]
    pub tot_band_max: Option<f64>,
    pub vat_standard_rate: f64,
    /// Kenya monthly rental income tax on gross residential rent (final tax for residents in the MRI regime).
    #[serde(default)]
    pub rental_income_tax_residential: f64,
    /// Withholding on commercial rent paid to resident landlords.
    #[serde(default)]
    pub wht_rent_commercial_resident: f64,
    /// Withholding rates on payments to residents, by payment type ("dividends", "interest", "royalties",
    /// "management_fees", "professional_fees", "contractual_fees"). Rent is in the two fields above. Empty = not held.
    #[serde(default)]
    pub wht_rates_resident: BTreeMap<String, f64>,
    /// Withholding rates on payments to non-residents, by the same payment types plus "rent".
    #[serde(default)]
    pub wht_rates_non_resident: BTreeMap<String, f64>,
    /// Stamp duty on a transfer of land or buildings, by location (Kenya: 4% in a municipality, 2% elsewhere).
    #[serde(default)]
    pub stamp_duty_rate_urban: f64,
    #[serde(default)]
    pub stamp_duty_rate_rural: f64,
    /// Capital gains tax on the net gain from a transfer of property.
    #[serde(default)]
    pub cgt_rate: f64,
    /// Corporate income tax: resident companies, and non-resident companies with a permanent establishment.
    #[serde(default)]
    pub corporate_tax_rate_resident: f64,
    #[serde(default)]
    pub corporate_tax_rate_non_resident: f64,
    /// Digital service tax on gross digital-market revenue.
    #[serde(default)]
    pub digital_service_tax_rate: f64,
    /// Taxable supplies in 12 months above which VAT registration is required. 0 = not held.
    #[serde(default)]
    pub vat_registration_threshold: f64,
    #[serde(default)]
    pub employer_levies: Vec<EmployerLevy>,
    #[serde(default)]
    pub local_service_tax_bands: Vec<FlatAmountBand>,
    pub par_30_limit: f64,
    pub par_90_limit: f64,
    pub sasra_core_capital_min: f64,
}

impl JurisdictionRules {
    /// Stamp duty rate for a property transfer: the urban rate when `urban`, the rural rate otherwise.
    pub fn stamp_duty_rate(&self, urban: bool) -> f64 {
        if urban { self.stamp_duty_rate_urban } else { self.stamp_duty_rate_rural }
    }

    /// Withholding rate for a payment type, or None when the version holds no rate for it (callers must refuse,
    /// not withhold 0). Resident rent comes from `wht_rent_commercial_resident` / `rental_income_tax_residential`.
    pub fn wht_rate(&self, payment_type: &str, resident: bool) -> Option<f64> {
        let kind = payment_type.trim().to_lowercase();
        if resident {
            match kind.as_str() {
                "rent" | "commercial_rent" if self.wht_rent_commercial_resident > 0.0 => {
                    return Some(self.wht_rent_commercial_resident)
                }
                "residential_rent" if self.rental_income_tax_residential > 0.0 => {
                    return Some(self.rental_income_tax_residential)
                }
                _ => {}
            }
            self.wht_rates_resident.get(&kind).copied()
        } else {
            let kind = if kind.ends_with("rent") { "rent".to_string() } else { kind };
            self.wht_rates_non_resident.get(&kind).copied()
        }
    }

    /// Corporate income tax rate for a resident company or a non-resident's permanent establishment.
    pub fn corporate_tax_rate(&self, resident: bool) -> f64 {
        if resident { self.corporate_tax_rate_resident } else { self.corporate_tax_rate_non_resident }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct RuleSource {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct RulePack {
    pub jurisdiction: String,
    /// Stable id of this version, e.g. "KE-2024-12-27". Recorded with every answer computed from it.
    pub version: String,
    pub effective_from: String,
    /// Last day in force, inclusive. None = still in force.
    #[serde(default)]
    pub valid_to: Option<String>,
    pub currency: String,
    #[serde(default)]
    pub sources: Vec<RuleSource>,
    /// Figures in this pack that were not checked against the statute or the authority's own publication.
    #[serde(default)]
    pub unverified: Vec<String>,
    #[serde(default)]
    pub notes: Vec<String>,
    pub rules: JurisdictionRules,
}

impl RulePack {
    pub fn valid_from_date(&self) -> NaiveDate {
        parse_date(&self.effective_from).unwrap_or(NaiveDate::MIN)
    }
    pub fn valid_to_date(&self) -> Option<NaiveDate> {
        self.valid_to.as_deref().and_then(parse_date)
    }
    pub fn in_force_on(&self, as_of: NaiveDate) -> bool {
        as_of >= self.valid_from_date() && self.valid_to_date().map_or(true, |end| as_of <= end)
    }
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

#[derive(Debug, Clone, PartialEq)]
pub enum RuleSelectError {
    /// No version of this jurisdiction's rules is in force on `as_of`.
    NoRule { jurisdiction: String, as_of: NaiveDate, earliest: Option<NaiveDate>, latest_end: Option<NaiveDate> },
    /// A rule file failed to parse or the versions overlap (a build defect, caught by the tests).
    Malformed(String),
}

impl std::fmt::Display for RuleSelectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoRule { jurisdiction, as_of, earliest, latest_end } => {
                write!(f, "NO_RULE: no {jurisdiction} rule version is in force on {as_of}")?;
                match (earliest, latest_end) {
                    (Some(e), _) if as_of < e => write!(f, " (earliest version held starts {e})"),
                    (_, Some(l)) => write!(f, " (latest version held ended {l})"),
                    _ => Ok(()),
                }
            }
            Self::Malformed(m) => write!(f, "MALFORMED_RULES: {m}"),
        }
    }
}

impl std::error::Error for RuleSelectError {}

/// Every rule file, by folder. A test fails if a `rules_*.json` exists on disk but is not listed here.
const PACK_FILES: &[(&str, &str, &str)] = &[
    ("kenya", "rules_2024-02-01.json", include_str!("../kenya/rules_2024-02-01.json")),
    ("kenya", "rules_2024-03-19.json", include_str!("../kenya/rules_2024-03-19.json")),
    ("kenya", "rules_2024-10-01.json", include_str!("../kenya/rules_2024-10-01.json")),
    ("kenya", "rules_2024-12-27.json", include_str!("../kenya/rules_2024-12-27.json")),
    ("kenya", "rules_2025-02-01.json", include_str!("../kenya/rules_2025-02-01.json")),
    ("kenya", "rules_2026-02-01.json", include_str!("../kenya/rules_2026-02-01.json")),
    ("uganda", "rules_2025-01-01.json", include_str!("../uganda/rules_2025-01-01.json")),
    ("uganda", "rules_2026-07-01.json", include_str!("../uganda/rules_2026-07-01.json")),
    ("tanzania", "rules_2025-01-01.json", include_str!("../tanzania/rules_2025-01-01.json")),
    ("rwanda", "rules_2025.json", include_str!("../rwanda/rules_2025.json")),
    ("ethiopia", "rules_2025.json", include_str!("../ethiopia/rules_2025.json")),
    ("nigeria", "rules_2025.json", include_str!("../nigeria/rules_2025.json")),
    ("south_africa", "rules_2025.json", include_str!("../south_africa/rules_2025.json")),
];

fn load_all() -> Result<HashMap<String, Vec<RulePack>>, String> {
    let mut by_country: HashMap<String, Vec<RulePack>> = HashMap::new();
    for (country, file, text) in PACK_FILES {
        let pack: RulePack = serde_json::from_str(text).map_err(|e| format!("{country}/{file}: {e}"))?;
        if parse_date(&pack.effective_from).is_none() {
            return Err(format!("{country}/{file}: effective_from {:?} is not YYYY-MM-DD", pack.effective_from));
        }
        if let Some(end) = &pack.valid_to {
            let end = parse_date(end).ok_or_else(|| format!("{country}/{file}: valid_to {end:?} is not YYYY-MM-DD"))?;
            if end < pack.valid_from_date() {
                return Err(format!("{country}/{file}: valid_to is before effective_from"));
            }
        }
        by_country.entry((*country).to_string()).or_default().push(pack);
    }
    for (country, packs) in by_country.iter_mut() {
        packs.sort_by_key(|p| p.valid_from_date());
        for pair in packs.windows(2) {
            match pair[0].valid_to_date() {
                None => return Err(format!("{country}: {} is open-ended but {} follows it", pair[0].version, pair[1].version)),
                Some(end) if end >= pair[1].valid_from_date() => {
                    return Err(format!("{country}: {} overlaps {}", pair[0].version, pair[1].version))
                }
                _ => {}
            }
        }
    }
    Ok(by_country)
}

static PACKS: Lazy<Result<HashMap<String, Vec<RulePack>>, String>> = Lazy::new(load_all);

fn country_key(jurisdiction: Jurisdiction) -> String {
    jurisdiction.as_str().to_lowercase().replace(' ', "_")
}

/// All versions held for a jurisdiction, oldest first (empty if none).
pub fn rule_versions(jurisdiction: Jurisdiction) -> Result<Vec<RulePack>, RuleSelectError> {
    let packs = PACKS.as_ref().map_err(|e| RuleSelectError::Malformed(e.clone()))?;
    Ok(packs.get(&country_key(jurisdiction)).cloned().unwrap_or_default())
}

/// The rule pack in force for `jurisdiction` on `as_of`.
pub fn select_pack(jurisdiction: Jurisdiction, as_of: NaiveDate) -> Result<RulePack, RuleSelectError> {
    let versions = rule_versions(jurisdiction)?;
    if let Some(p) = versions.iter().find(|p| p.in_force_on(as_of)) {
        return Ok(p.clone());
    }
    Err(RuleSelectError::NoRule {
        jurisdiction: country_key(jurisdiction),
        as_of,
        earliest: versions.first().map(|p| p.valid_from_date()),
        latest_end: versions.last().and_then(|p| p.valid_to_date()),
    })
}

/// The rules in force on `effective_date`. Err carries the NO_RULE message; it never falls back to another version.
pub fn get_rules(jurisdiction: Jurisdiction, effective_date: NaiveDate) -> Result<JurisdictionRules, String> {
    select_pack(jurisdiction, effective_date).map(|p| p.rules).map_err(|e| e.to_string())
}

/// Start date of the newest version held, for callers with no clock (wasm32). None when nothing is held.
pub fn latest_version_start(jurisdiction: Jurisdiction) -> Option<NaiveDate> {
    rule_versions(jurisdiction).ok()?.last().map(|p| p.valid_from_date())
}

/// Today's date, the default `as_of` for a question that names no date. Formulas used to default to 2025-01-01,
/// which silently answered "now" questions with old rules.
pub fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// Track 3 Wave 3.2: delegates to `senti_geography_truth` (the new
/// canonical Geography Truth engine) instead of hardcoding a second
/// currency table here that would drift from it. Only the
/// Jurisdiction-enum-variant -> ISO-code translation stays local to this
/// crate (deliberately not pushed into geography_truth itself, which has
/// zero dependencies by design — see that crate's own doc comment on why
/// it doesn't know about `senti_fee_engine::Jurisdiction`).
fn iso_code_for(jurisdiction: Jurisdiction) -> &'static str {
    match jurisdiction {
        Jurisdiction::Kenya => "KE",
        Jurisdiction::Uganda => "UG",
        Jurisdiction::Tanzania => "TZ",
        Jurisdiction::Rwanda => "RW",
        Jurisdiction::Ethiopia => "ET",
        Jurisdiction::Nigeria => "NG",
        Jurisdiction::SouthAfrica => "ZA",
        Jurisdiction::Global => "GLOBAL",
    }
}

pub fn get_currency(jurisdiction: Jurisdiction, _effective_date: NaiveDate) -> String {
    let iso_code = iso_code_for(jurisdiction);
    senti_geography_truth::lookup(iso_code)
        .map(|profile| profile.currency.to_string())
        .unwrap_or_else(|| senti_geography_truth::global_fallback().currency.to_string())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn d(s: &str) -> NaiveDate {
        parse_date(s).unwrap()
    }

    #[test]
    fn every_rule_file_on_disk_is_compiled_in_and_parses() {
        assert!(PACKS.is_ok(), "{:?}", PACKS.as_ref().err());
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for entry in std::fs::read_dir(root).unwrap() {
            let dir = entry.unwrap().path();
            if !dir.is_dir() {
                continue;
            }
            let country = dir.file_name().unwrap().to_string_lossy().to_string();
            for f in std::fs::read_dir(&dir).unwrap() {
                let name = f.unwrap().file_name().to_string_lossy().to_string();
                if name.starts_with("rules_") && name.ends_with(".json") {
                    assert!(PACK_FILES.iter().any(|(c, n, _)| *c == country && *n == name), "{country}/{name} is not in PACK_FILES");
                }
            }
        }
    }

    #[test]
    fn kenya_versions_are_contiguous_with_no_gaps() {
        let v = rule_versions(Jurisdiction::Kenya).unwrap();
        assert_eq!(v.len(), 6);
        for pair in v.windows(2) {
            assert_eq!(pair[0].valid_to_date().unwrap().succ_opt().unwrap(), pair[1].valid_from_date(), "{} -> {}", pair[0].version, pair[1].version);
        }
        assert!(v.last().unwrap().valid_to.is_none(), "the current version is open-ended");
    }

    #[test]
    fn turnover_tax_changes_on_19_march_2024() {
        assert_eq!(get_rules(Jurisdiction::Kenya, d("2024-03-18")).unwrap().tot_rate, 0.03);
        assert_eq!(get_rules(Jurisdiction::Kenya, d("2024-03-19")).unwrap().tot_rate, 0.015);
        assert_eq!(select_pack(Jurisdiction::Kenya, d("2024-03-19")).unwrap().version, "KE-2024-03-19");
    }

    #[test]
    fn shif_and_housing_levy_become_paye_deductible_on_27_december_2024() {
        let before = get_rules(Jurisdiction::Kenya, d("2024-12-26")).unwrap();
        let after = get_rules(Jurisdiction::Kenya, d("2024-12-27")).unwrap();
        assert_eq!(before.paye_deductions, vec!["nssf"]);
        assert_eq!(after.paye_deductions, vec!["nssf", "shif", "housing_levy"]);
        assert_eq!((before.housing_levy_relief_rate, after.housing_levy_relief_rate), (0.15, 0.0));
    }

    #[test]
    fn nssf_upper_limit_follows_the_phases() {
        let uel = |s| get_rules(Jurisdiction::Kenya, d(s)).unwrap().nssf_tiers.last().unwrap().to;
        assert_eq!(uel("2025-01-31"), 36000.0);
        assert_eq!(uel("2025-02-01"), 72000.0);
        assert_eq!(uel("2026-02-01"), 108000.0);
        assert_eq!(uel("2026-12-07"), 108000.0);
    }

    #[test]
    fn a_date_before_the_earliest_version_is_no_rule_not_a_fallback() {
        let e = select_pack(Jurisdiction::Kenya, d("2023-12-31")).unwrap_err();
        assert!(matches!(e, RuleSelectError::NoRule { .. }));
        assert!(e.to_string().starts_with("NO_RULE: no kenya rule version is in force on 2023-12-31"), "{e}");
        assert!(get_rules(Jurisdiction::Global, d("2025-06-01")).unwrap_err().starts_with("NO_RULE"));
    }

    #[test]
    fn uganda_switches_schedule_on_1_july_2026() {
        let threshold = |s| get_rules(Jurisdiction::Uganda, d(s)).unwrap().paye_bands[0].to.unwrap();
        assert_eq!(threshold("2026-06-30"), 235000.0);
        assert_eq!(threshold("2026-07-01"), 335000.0);
    }

    #[test]
    fn tanzania_has_real_bands_and_levies() {
        let r = get_rules(Jurisdiction::Tanzania, d("2025-06-01")).unwrap();
        assert_eq!(r.paye_bands.len(), 5);
        assert_eq!(r.paye_bands[0].to, Some(270000.0));
        assert!(r.employer_levies.iter().any(|l| l.name == "SDL" && l.rate == 0.035));
    }

    #[test]
    fn kenya_shared_rates_are_held_in_every_version() {
        // A-30: these used to be constants in the Python engine (and stamp duty in Rust real_estate too). The values
        // are unchanged from the code they replaced and are listed as unverified in every pack.
        for p in rule_versions(Jurisdiction::Kenya).unwrap() {
            let r = &p.rules;
            assert_eq!((r.stamp_duty_rate(true), r.stamp_duty_rate(false)), (0.04, 0.02), "{}", p.version);
            assert_eq!(r.cgt_rate, 0.15, "{}", p.version);
            assert_eq!((r.corporate_tax_rate(true), r.corporate_tax_rate(false)), (0.30, 0.375), "{}", p.version);
            assert_eq!(r.digital_service_tax_rate, 0.015, "{}", p.version);
            assert_eq!(r.vat_registration_threshold, 5_000_000.0, "{}", p.version);
            assert_eq!(r.wht_rate("dividends", true), Some(0.05), "{}", p.version);
            assert_eq!(r.wht_rate("interest", true), Some(0.15), "{}", p.version);
            assert_eq!(r.wht_rate("contractual_fees", true), Some(0.03), "{}", p.version);
            assert_eq!(r.wht_rate("rent", true), Some(0.10), "{}", p.version);
            assert_eq!(r.wht_rate("residential_rent", true), Some(0.075), "{}", p.version);
            assert_eq!(r.wht_rate("royalties", false), Some(0.20), "{}", p.version);
            assert_eq!(r.wht_rate("commercial_rent", false), Some(0.30), "{}", p.version);
            assert_eq!(r.wht_rate("bribes", true), None, "an unknown payment type has no rate");
            for field in ["stamp_duty_rate", "cgt_rate", "corporate_tax_rate", "digital_service_tax_rate",
                          "vat_registration_threshold", "wht_rates"] {
                assert!(p.unverified.iter().any(|u| u.starts_with(field)), "{} does not list {field} as unverified", p.version);
            }
        }
    }

    #[test]
    fn packs_without_the_new_fields_still_parse_with_zero_defaults() {
        let r = get_rules(Jurisdiction::Rwanda, d("2025-06-01")).unwrap();
        assert_eq!((r.cgt_rate, r.stamp_duty_rate(true)), (0.0, 0.0));
        assert!(r.wht_rates_resident.is_empty());
        assert_eq!(r.wht_rate("dividends", true), None);
    }

    #[test]
    fn every_pack_cites_sources_and_kenya_uganda_tanzania_list_what_is_unverified() {
        for j in [Jurisdiction::Kenya, Jurisdiction::Uganda, Jurisdiction::Tanzania] {
            for p in rule_versions(j).unwrap() {
                assert!(!p.sources.is_empty(), "{} has no sources", p.version);
                assert!(!p.unverified.is_empty(), "{} should list what was not verified", p.version);
            }
        }
    }
}
