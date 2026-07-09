//! File: platform/geography_truth/src/lib.rs
//!
//! Senti Geography Truth Engine — Track 3 Wave 3.2.
//!
//! A canonical, pure, DB-free country reference registry, following
//! `platform::chronos`'s exact proven shape (see its own doc comment: "no
//! dependency on tokio, sqlx, or any network stack"). Deliberately has NO
//! dependency on `senti_fee_engine::Jurisdiction` or any other crate —
//! this is meant to be the *lowest*-level Truth Platform sibling that
//! others (fee/jurisdictions, Chronos's OrganizationClock, governance.rs)
//! read from, not the other way round; a dependency in the other
//! direction would risk a cycle since `jurisdictions/legal_pack` already
//! depends on `senti_fee_engine`.
//!
//! Callers that already have a `senti_fee_engine::Jurisdiction` or a
//! `jurisdiction_code` string (e.g. `core/api/src/governance.rs`) map it
//! to this crate's ISO 3166-1 alpha-2 `iso_code` at the call site — kept
//! deliberately outside this crate to avoid the circular-dependency risk
//! above.

use std::collections::HashMap;
use once_cell::sync::Lazy;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CountryProfile {
    /// ISO 3166-1 alpha-2, e.g. "KE".
    pub iso_code:              &'static str,
    pub name:                  &'static str,
    /// ISO 4217, e.g. "KES".
    pub currency:              &'static str,
    /// IANA timezone identifier, e.g. "Africa/Nairobi".
    pub timezone:              &'static str,
    /// BCP-47 locale tag, e.g. "en-KE".
    pub default_locale:        &'static str,
    /// A short tag other systems (Policy Engine, Sentinel) key regulatory
    /// behavior off of — not a legal citation, just a routing tag.
    pub regulatory_regime:     &'static str,
    /// Coarse region used for future data-residency/storage-tiering
    /// decisions (Track 3's "multi-region data residency" item, deferred
    /// implementation-wise but this is the field that decision hangs on).
    pub data_residency_region: &'static str,
}

static COUNTRY_REGISTRY: Lazy<HashMap<&'static str, CountryProfile>> = Lazy::new(|| {
    let profiles = vec![
        CountryProfile {
            iso_code: "KE", name: "Kenya", currency: "KES", timezone: "Africa/Nairobi",
            default_locale: "en-KE", regulatory_regime: "kenya_cbk_sasra", data_residency_region: "africa_east",
        },
        CountryProfile {
            iso_code: "NG", name: "Nigeria", currency: "NGN", timezone: "Africa/Lagos",
            default_locale: "en-NG", regulatory_regime: "nigeria_cbn", data_residency_region: "africa_west",
        },
        CountryProfile {
            iso_code: "TZ", name: "Tanzania", currency: "TZS", timezone: "Africa/Dar_es_Salaam",
            default_locale: "sw-TZ", regulatory_regime: "tanzania_bot", data_residency_region: "africa_east",
        },
        CountryProfile {
            iso_code: "RW", name: "Rwanda", currency: "RWF", timezone: "Africa/Kigali",
            default_locale: "en-RW", regulatory_regime: "rwanda_bnr", data_residency_region: "africa_east",
        },
        CountryProfile {
            iso_code: "ET", name: "Ethiopia", currency: "ETB", timezone: "Africa/Addis_Ababa",
            default_locale: "en-ET", regulatory_regime: "ethiopia_nbe", data_residency_region: "africa_east",
        },
        CountryProfile {
            iso_code: "ZA", name: "South Africa", currency: "ZAR", timezone: "Africa/Johannesburg",
            default_locale: "en-ZA", regulatory_regime: "south_africa_sarb", data_residency_region: "africa_south",
        },
        CountryProfile {
            iso_code: "UG", name: "Uganda", currency: "UGX", timezone: "Africa/Kampala",
            default_locale: "en-UG", regulatory_regime: "uganda_bou", data_residency_region: "africa_east",
        },
        // Fallback profile for jurisdictions with no dedicated tax/legal
        // pack yet (matches `senti_fee_engine::Jurisdiction::Global` and
        // `fee/jurisdictions::get_currency`'s own "_ => USD" fallback).
        CountryProfile {
            iso_code: "GLOBAL", name: "Global", currency: "USD", timezone: "UTC",
            default_locale: "en-US", regulatory_regime: "unregulated_default", data_residency_region: "global",
        },
    ];
    profiles.into_iter().map(|p| (p.iso_code, p)).collect()
});

/// Look up a country profile by ISO 3166-1 alpha-2 code (case-insensitive).
/// Returns the "GLOBAL" fallback profile's fields are NOT auto-substituted
/// here — an unknown code is a genuine `None`, letting the caller decide
/// whether falling back to Global is appropriate for its use case.
pub fn lookup(iso_code: &str) -> Option<CountryProfile> {
    COUNTRY_REGISTRY.get(iso_code.to_uppercase().as_str()).cloned()
}

/// Explicit fallback profile for jurisdictions this registry has no
/// specific entry for yet.
pub fn global_fallback() -> CountryProfile {
    COUNTRY_REGISTRY.get("GLOBAL").cloned().expect("GLOBAL fallback profile is always present")
}

/// All countries this registry currently has real profiles for (excludes
/// the GLOBAL fallback) — useful for admin/debug listing.
pub fn known_countries() -> Vec<CountryProfile> {
    COUNTRY_REGISTRY.values().filter(|p| p.iso_code != "GLOBAL").cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kenya_lookup_is_case_insensitive() {
        assert_eq!(lookup("ke").unwrap().currency, "KES");
        assert_eq!(lookup("KE").unwrap().currency, "KES");
    }

    #[test]
    fn unknown_code_returns_none_not_a_silent_fallback() {
        assert!(lookup("ZZ").is_none());
    }

    #[test]
    fn global_fallback_is_always_available() {
        assert_eq!(global_fallback().currency, "USD");
    }

    #[test]
    fn known_countries_excludes_global() {
        assert!(!known_countries().iter().any(|p| p.iso_code == "GLOBAL"));
        assert_eq!(known_countries().len(), 7);
    }
}
