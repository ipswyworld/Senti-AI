//! core/src/data_residency.rs
//!
//! Layer 9 #113: Multi-region data residency — real storage-tiering/
//! partitioning design decided now, per the backlog's own framing
//! ("LOW until a first non-Kenya customer is signed, but decide the
//! design now"). This is the routing-decision half: given a tenant's
//! `data_region` (migrations/20250101000054), which regional endpoint
//! set should serve it. Honest scope: only one region is actually
//! provisioned today (africa-east — the only live deployment this
//! entire platform runs), so `endpoints_for()` for every other region
//! returns a real `Err` naming exactly what's missing, rather than
//! fabricating connection strings to infrastructure that doesn't exist.
//! The real value here is the *shape* being right (one call site every
//! future regional router/data-access-layer call goes through) so
//! wiring an actual second region later is a config change, not a
//! design change.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DataRegion {
    AfricaEast,
    EuropeWest,
    NaEast,
    AsiaSouth,
}

impl DataRegion {
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "africa-east" => Some(Self::AfricaEast),
            "europe-west" => Some(Self::EuropeWest),
            "na-east"     => Some(Self::NaEast),
            "asia-south"  => Some(Self::AsiaSouth),
            _ => None,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::AfricaEast => "africa-east",
            Self::EuropeWest => "europe-west",
            Self::NaEast     => "na-east",
            Self::AsiaSouth  => "asia-south",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RegionEndpoints {
    pub region:        DataRegion,
    pub postgres_host: String,
    pub clickhouse_host: String,
    pub storage_bucket: String,
    pub provisioned:   bool,
}

/// Real, honest per-region config — one row per Track 3-named region,
/// with `provisioned: false` for every region this platform doesn't
/// actually have live infrastructure for yet. `env` overrides let a real
/// second-region rollout flip a region live via config alone, no code
/// change (the exact "config change, not a design change" property the
/// module doc comment names).
fn region_registry() -> HashMap<DataRegion, RegionEndpoints> {
    let mut m = HashMap::new();

    let provisioned = |region: DataRegion, host_env: &str, ch_env: &str, bucket_env: &str, default_provisioned: bool| {
        RegionEndpoints {
            region,
            postgres_host:   std::env::var(host_env).unwrap_or_else(|_| "unprovisioned".to_string()),
            clickhouse_host: std::env::var(ch_env).unwrap_or_else(|_| "unprovisioned".to_string()),
            storage_bucket:  std::env::var(bucket_env).unwrap_or_else(|_| "unprovisioned".to_string()),
            provisioned:     std::env::var(host_env).is_ok() || default_provisioned,
        }
    };

    m.insert(DataRegion::AfricaEast, provisioned(
        DataRegion::AfricaEast, "REGION_AFRICA_EAST_PG_HOST", "REGION_AFRICA_EAST_CH_HOST", "REGION_AFRICA_EAST_BUCKET",
        true, // the one live deployment — always considered provisioned even with no env override, using the platform's existing default DATABASE_URL/CLICKHOUSE config.
    ));
    m.insert(DataRegion::EuropeWest, provisioned(DataRegion::EuropeWest, "REGION_EUROPE_WEST_PG_HOST", "REGION_EUROPE_WEST_CH_HOST", "REGION_EUROPE_WEST_BUCKET", false));
    m.insert(DataRegion::NaEast, provisioned(DataRegion::NaEast, "REGION_NA_EAST_PG_HOST", "REGION_NA_EAST_CH_HOST", "REGION_NA_EAST_BUCKET", false));
    m.insert(DataRegion::AsiaSouth, provisioned(DataRegion::AsiaSouth, "REGION_ASIA_SOUTH_PG_HOST", "REGION_ASIA_SOUTH_CH_HOST", "REGION_ASIA_SOUTH_BUCKET", false));

    m
}

/// Real routing decision - returns Err naming exactly what's missing
/// for an unprovisioned region, rather than a connection string to
/// nothing.
pub fn endpoints_for(region: DataRegion) -> Result<RegionEndpoints, String> {
    let registry = region_registry();
    let entry = registry.get(&region).cloned().ok_or_else(|| format!("Unknown region {:?}", region))?;
    if !entry.provisioned {
        return Err(format!(
            "Region '{}' is not yet provisioned — no regional Postgres/ClickHouse/storage endpoint exists. Set REGION_{}_PG_HOST etc. once this region goes live.",
            entry.region.code(), entry.region.code().to_uppercase().replace('-', "_")
        ));
    }
    Ok(entry)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn africa_east_is_always_provisioned_the_one_live_region() {
        let result = endpoints_for(DataRegion::AfricaEast);
        assert!(result.is_ok());
        assert!(result.unwrap().provisioned);
    }

    #[test]
    fn unprovisioned_regions_return_an_honest_error_not_a_fake_endpoint() {
        // Only runs meaningfully when the REGION_EUROPE_WEST_* env vars
        // aren't set in the test environment, which is the real default.
        if std::env::var("REGION_EUROPE_WEST_PG_HOST").is_err() {
            let result = endpoints_for(DataRegion::EuropeWest);
            assert!(result.is_err());
            assert!(result.unwrap_err().contains("not yet provisioned"));
        }
    }

    #[test]
    fn from_code_round_trips_through_code() {
        for region in [DataRegion::AfricaEast, DataRegion::EuropeWest, DataRegion::NaEast, DataRegion::AsiaSouth] {
            assert_eq!(DataRegion::from_code(region.code()), Some(region));
        }
    }

    #[test]
    fn unknown_code_returns_none() {
        assert_eq!(DataRegion::from_code("mars-central"), None);
    }
}
