//! File: platform/identity_truth/src/lib.rs
//!
//! Senti Identity Truth Engine — Track 3 #112.
//!
//! A canonical, pure, DB-free registry answering "what does KYC tier X
//! actually mean" — what evidence it requires, what trust weight it
//! carries, what transaction ceiling it unlocks. Mirrors
//! `platform::geography_truth`'s exact proven shape. Deliberately has NO
//! dependency on `core::identity_graph` (the real DB-backed entity
//! resolution engine) or `core::compliance::onboarding` (the real
//! DB-backed CDD/EDD workflow) — those are the *consumers* that decide
//! which real user record maps to which tier; this crate is the
//! reference table both should read tier semantics from instead of each
//! hardcoding its own definition (onboarding.rs's own
//! EDD_VOLUME_THRESHOLD_KES constant is exactly the kind of
//! independently-hardcoded value this registry is meant to be the
//! single source for going forward).

use std::collections::HashMap;
use once_cell::sync::Lazy;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum VerificationTier {
    Unverified,
    Basic,     // phone number verified only
    Standard,  // government ID + basic CDD
    Enhanced,  // government ID + proof of address + source-of-funds (EDD)
    Corporate, // beneficial-ownership-resolved business entity
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierProfile {
    pub tier:                    VerificationTier,
    pub name:                    String,
    pub required_evidence:       Vec<String>,
    /// Deterministic trust weight (0.0-1.0) — the real, honest input
    /// core::reputation's multi-factor scoring already uses tenure +
    /// verification as one of its three weighted factors (confirmed by
    /// reading core/src/reputation/mod.rs directly: "tenure×verification
    /// 0.2") but had no canonical per-tier weight table to read from
    /// before this — it's free to keep computing its own blend, this is
    /// just the one number this specific factor should now come from.
    pub trust_weight:            f64,
    /// A ceiling this tier unlocks BEFORE any jurisdiction-specific CDD/
    /// EDD threshold (jurisdiction_rules table) additionally applies —
    /// the two are complementary, not duplicative: this is "what this
    /// verification level itself vouches for," jurisdiction_rules is
    /// "what this specific country additionally requires regardless of
    /// tier."
    pub base_transaction_ceiling_usd: f64,
}

static TIER_REGISTRY: Lazy<HashMap<VerificationTier, TierProfile>> = Lazy::new(|| {
    let profiles = vec![
        TierProfile { tier: VerificationTier::Unverified, name: "Unverified".to_string(), required_evidence: vec![], trust_weight: 0.0, base_transaction_ceiling_usd: 0.0 },
        TierProfile { tier: VerificationTier::Basic, name: "Basic".to_string(), required_evidence: vec!["phone_verified".to_string()], trust_weight: 0.25, base_transaction_ceiling_usd: 100.0 },
        TierProfile { tier: VerificationTier::Standard, name: "Standard".to_string(), required_evidence: vec!["government_id".to_string(), "basic_cdd".to_string()], trust_weight: 0.55, base_transaction_ceiling_usd: 5000.0 },
        TierProfile { tier: VerificationTier::Enhanced, name: "Enhanced".to_string(), required_evidence: vec!["government_id".to_string(), "proof_of_address".to_string(), "source_of_funds".to_string()], trust_weight: 0.8, base_transaction_ceiling_usd: 50000.0 },
        TierProfile { tier: VerificationTier::Corporate, name: "Corporate".to_string(), required_evidence: vec!["certificate_of_incorporation".to_string(), "beneficial_ownership_resolved".to_string(), "director_kyc".to_string()], trust_weight: 0.9, base_transaction_ceiling_usd: 250000.0 },
    ];
    profiles.into_iter().map(|p| (p.tier, p)).collect()
});

pub fn profile_for(tier: VerificationTier) -> TierProfile {
    TIER_REGISTRY.get(&tier).cloned().expect("every VerificationTier variant has a registered profile")
}

/// Real, deterministic tier resolution from a set of evidence strings a
/// caller (e.g. core::compliance::onboarding) already collected — the
/// highest tier whose full required_evidence set is a subset of what
/// was actually provided.
pub fn resolve_tier(evidence: &[&str]) -> VerificationTier {
    let provided: std::collections::HashSet<&str> = evidence.iter().copied().collect();
    let mut best = VerificationTier::Unverified;
    for tier in [VerificationTier::Corporate, VerificationTier::Enhanced, VerificationTier::Standard, VerificationTier::Basic] {
        let profile = profile_for(tier);
        if profile.required_evidence.iter().all(|req| provided.contains(req.as_str())) {
            best = tier;
            break;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_tier_picks_the_highest_satisfied_tier() {
        let evidence = ["government_id", "basic_cdd"];
        assert_eq!(resolve_tier(&evidence), VerificationTier::Standard);
    }

    #[test]
    fn no_evidence_resolves_to_unverified() {
        assert_eq!(resolve_tier(&[]), VerificationTier::Unverified);
    }

    #[test]
    fn partial_evidence_does_not_falsely_satisfy_a_higher_tier() {
        // has government_id but not proof_of_address/source_of_funds —
        // must not resolve to Enhanced.
        let evidence = ["government_id"];
        let tier = resolve_tier(&evidence);
        assert_ne!(tier, VerificationTier::Enhanced);
        assert_ne!(tier, VerificationTier::Standard); // basic_cdd also missing
    }

    #[test]
    fn every_tier_has_a_registered_profile() {
        for tier in [VerificationTier::Unverified, VerificationTier::Basic, VerificationTier::Standard, VerificationTier::Enhanced, VerificationTier::Corporate] {
            let _ = profile_for(tier); // panics via .expect() if missing
        }
    }
}
