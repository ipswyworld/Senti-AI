// jurisdictions/legal_pack/src/lib.rs
//
// Track 3 Wave 3.1: Jurisdiction rule packs — legal/KYC/licensing layer.
//
// `fee/jurisdictions/` already covers tax/statutory *math* per country
// (PAYE bands, VAT, NSSF tiers, etc.) — this crate is the deliberately
// distinct sibling scoped in `jurisdictions/CHARTER.md`: licensing
// requirements, KYC document lists, AML/CDD thresholds, and data
// protection law references, not tax calculation. Same loader shape as
// `senti-fee-jurisdiction` (file-backed JSON + a process-lifetime cache)
// so the two crates stay recognizably parallel, and reuses
// `senti_fee_engine::Jurisdiction` rather than defining a second,
// drift-prone country enum (the exact duplication risk Wave 3.5's
// `shared/` library work is separately about to address).
//
// Populated so far: Kenya + the 5 pan-African expansion targets that
// already have partial tax-jurisdiction data (Nigeria, Tanzania, Rwanda,
// Ethiopia, South Africa). Uganda/Global stay unpopulated (fee/jurisdictions
// itself has no real content for Uganda yet either — no point building
// the legal layer ahead of the tax layer for a country nobody's using).
// Per-country subfolders `agents/`, `fee_extensions/`, `languages/`,
// `packs/`, `sentinel_rules/`, `templates/` remain intentionally empty —
// each belongs to a different, later system (Digital Workers, Fee Engine
// extensions, Localization, Marketplace, Sentinel per-country rules,
// document templates) per CHARTER.md's own scope note, not this pack.

use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use serde::{Serialize, Deserialize};
use senti_fee_engine::Jurisdiction;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KycRequirement {
    pub document:      String,
    pub required_for:  String, // e.g. "individual", "business", "beneficial_owner"
    pub notes:          Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LicensingStep {
    pub authority:      String, // issuing regulator/registrar
    pub license_name:   String,
    pub applies_to:     String, // business category this applies to
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AmlCddThresholds {
    pub cdd_threshold_local_currency:  f64,
    pub edd_threshold_local_currency:  f64,
    pub str_reporting_window_days:     i32, // suspicious transaction report filing window
    pub source_authority:               String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DataProtectionLaw {
    pub law_name:           String,
    pub year_enacted:       i32,
    pub regulator:          String,
    pub cross_border_transfer_rule: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LegalPack {
    pub jurisdiction:        String,
    pub version:             String,
    pub effective_from:      String,
    pub kyc_requirements:     Vec<KycRequirement>,
    pub licensing_steps:      Vec<LicensingStep>,
    pub aml_cdd:               AmlCddThresholds,
    pub data_protection_law:  DataProtectionLaw,
}

static LEGAL_PACK_CACHE: Lazy<Mutex<HashMap<String, LegalPack>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn get_legal_pack(jurisdiction: Jurisdiction) -> Result<LegalPack, String> {
    let country_key = jurisdiction.as_str().to_lowercase().replace(' ', "_");

    if let Ok(cache) = LEGAL_PACK_CACHE.lock() {
        if let Some(pack) = cache.get(&country_key) {
            return Ok(pack.clone());
        }
    }

    let file_path = format!(
        "c:/Users/LENOVO/Desktop/senti_v2/jurisdictions/{}/regulations/legal_pack.json",
        country_key
    );
    let content = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("No legal pack for jurisdiction '{}' at {}: {}", country_key, file_path, e))?;

    let pack: LegalPack = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse legal pack JSON for '{}': {}", country_key, e))?;

    if let Ok(mut cache) = LEGAL_PACK_CACHE.lock() {
        cache.insert(country_key, pack.clone());
    }

    Ok(pack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kenya_legal_pack_loads_and_parses() {
        let pack = get_legal_pack(Jurisdiction::Kenya).expect("Kenya legal pack should load");
        assert_eq!(pack.jurisdiction, "Kenya");
        assert!(!pack.kyc_requirements.is_empty());
        assert!(!pack.licensing_steps.is_empty());
    }

    #[test]
    fn uganda_legal_pack_is_intentionally_absent() {
        // Uganda has no fee/jurisdictions tax data yet either — the legal
        // layer deliberately isn't built ahead of it.
        assert!(get_legal_pack(Jurisdiction::Uganda).is_err());
    }
}
