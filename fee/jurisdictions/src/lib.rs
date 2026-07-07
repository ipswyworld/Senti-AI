use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use serde::{Serialize, Deserialize};
use chrono::NaiveDate;
use senti_fee_engine::Jurisdiction;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PayeBandRule {
    pub from: f64,
    pub to: Option<f64>,
    pub rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NssfTierRule {
    pub from: f64,
    pub to: f64,
    pub employee_rate: f64,
    pub employer_rate: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JurisdictionRules {
    pub paye_bands: Vec<PayeBandRule>,
    pub personal_relief: f64,
    pub nssf_tiers: Vec<NssfTierRule>,
    pub sha_rate: f64,
    pub housing_levy_rate: f64,
    pub tot_rate: f64,
    pub vat_standard_rate: f64,
    pub par_30_limit: f64,
    pub par_90_limit: f64,
    pub sasra_core_capital_min: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RulePack {
    pub jurisdiction: String,
    pub version: String,
    pub effective_from: String,
    pub currency: String,
    pub rules: JurisdictionRules,
}

static RULES_CACHE: Lazy<Mutex<HashMap<String, RulePack>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn get_rules(jurisdiction: Jurisdiction, _effective_date: NaiveDate) -> Result<JurisdictionRules, String> {
    let country_key = jurisdiction.as_str().to_lowercase().replace(" ", "_");
    
    if let Ok(cache) = RULES_CACHE.lock() {
        if let Some(pack) = cache.get(&country_key) {
            return Ok(pack.rules.clone());
        }
    }

    let file_path = format!("c:/Users/LENOVO/Desktop/senti_v2/fee/jurisdictions/{}/rules_2025.json", country_key);
    let content = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("Failed to read rules file at {}: {}", file_path, e))?;
    
    let pack: RulePack = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse rules JSON: {}", e))?;

    if let Ok(mut cache) = RULES_CACHE.lock() {
        cache.insert(country_key, pack.clone());
    }

    Ok(pack.rules)
}

pub fn get_currency(jurisdiction: Jurisdiction, _effective_date: NaiveDate) -> String {
    match jurisdiction {
        Jurisdiction::Kenya => "KES",
        Jurisdiction::Uganda => "UGX",
        Jurisdiction::Tanzania => "TZS",
        Jurisdiction::Rwanda => "RWF",
        Jurisdiction::Ethiopia => "ETB",
        Jurisdiction::Nigeria => "NGN",
        Jurisdiction::SouthAfrica => "ZAR",
        _ => "USD",
    }.to_string()
}
