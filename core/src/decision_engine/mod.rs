// core/src/decision_engine/mod.rs
//
// Track 2 Wave 3.20: Decision Engine — first slice. Weighted-criteria
// ranking over a set of candidate options (loan offers, bank connector
// rates, SACCO products, anything with comparable scored attributes) —
// the thing that actually recommends/ranks rather than just listing
// options for a human to compare unaided. Deliberately simple (linear
// weighted-sum scoring, not a full multi-criteria decision-analysis
// framework) — a real first slice other Wave 3 systems (Digital Workers,
// Sentinel) can call today rather than a research project.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Criterion {
    pub name:   String,
    pub weight: f64,
    /// Whether a higher raw value is better (e.g. "interest_earned") or
    /// worse (e.g. "cost", "risk_score") for this criterion — needed so
    /// the engine can normalize both kinds onto the same "higher score is
    /// better" scale before combining them.
    pub higher_is_better: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub candidate_id: String,
    pub label:        String,
    /// Raw attribute values, keyed by criterion name.
    pub attributes:   HashMap<String, f64>,
    /// ISO 4217 currency code the candidate's currency-denominated
    /// attributes (e.g. a fee amount, an interest cost in absolute
    /// terms) are quoted in. `None` means "not currency-denominated /
    /// caller already normalized" — this crate stays pure and currency-
    /// unaware; a currency-aware caller (Track 3 Wave 3.3's `core/api`
    /// wrapper) is responsible for converting every candidate onto one
    /// common currency *before* calling `rank`, since an actual FX
    /// lookup needs a network call this crate deliberately never makes.
    #[serde(default)]
    pub currency:     Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedCandidate {
    pub candidate_id: String,
    pub label:        String,
    pub score:        f64,
    /// Per-criterion contribution to the final score, so a caller can
    /// explain *why* one candidate outranked another rather than just
    /// showing a bare number — ties this into the Trust & Explainability
    /// Layer (Wave 3.19)'s spirit of showing reasoning, not just a verdict.
    pub breakdown:     HashMap<String, f64>,
}

/// Rank candidates by weighted-sum score across the given criteria.
/// Each criterion's raw values are min-max normalized across the
/// candidate set first (so criteria on different scales — e.g. an
/// interest rate percentage vs a KES fee amount — contribute
/// comparably), then combined by weight.
pub fn rank(candidates: &[Candidate], criteria: &[Criterion]) -> Vec<RankedCandidate> {
    if candidates.is_empty() || criteria.is_empty() {
        return vec![];
    }

    // Min/max per criterion across all candidates, for normalization.
    let mut min_max: HashMap<&str, (f64, f64)> = HashMap::new();
    for c in criteria {
        let values: Vec<f64> = candidates.iter()
            .filter_map(|cand| cand.attributes.get(&c.name).copied())
            .collect();
        if values.is_empty() {
            continue;
        }
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        min_max.insert(&c.name, (min, max));
    }

    let mut ranked: Vec<RankedCandidate> = candidates.iter().map(|cand| {
        let mut score = 0.0;
        let mut breakdown = HashMap::new();

        for criterion in criteria {
            let Some(&raw) = cand.attributes.get(&criterion.name) else { continue };
            let Some(&(min, max)) = min_max.get(criterion.name.as_str()) else { continue };

            let normalized = if (max - min).abs() < f64::EPSILON {
                1.0 // all candidates tie on this criterion — don't divide by zero, don't penalize
            } else if criterion.higher_is_better {
                (raw - min) / (max - min)
            } else {
                (max - raw) / (max - min)
            };

            let contribution = normalized * criterion.weight;
            score += contribution;
            breakdown.insert(criterion.name.clone(), contribution);
        }

        RankedCandidate { candidate_id: cand.candidate_id.clone(), label: cand.label.clone(), score, breakdown }
    }).collect();

    ranked.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_lower_interest_rate_higher_when_cost_matters_most() {
        let criteria = vec![
            Criterion { name: "interest_rate".into(), weight: 0.7, higher_is_better: false },
            Criterion { name: "approval_speed_days".into(), weight: 0.3, higher_is_better: false },
        ];
        let candidates = vec![
            Candidate { candidate_id: "bank_a".into(), label: "Bank A".into(), attributes: HashMap::from([("interest_rate".to_string(), 14.0), ("approval_speed_days".to_string(), 5.0)]), currency: None },
            Candidate { candidate_id: "bank_b".into(), label: "Bank B".into(), attributes: HashMap::from([("interest_rate".to_string(), 18.0), ("approval_speed_days".to_string(), 1.0)]), currency: None },
        ];

        let ranked = rank(&candidates, &criteria);
        assert_eq!(ranked[0].candidate_id, "bank_a"); // lower rate wins despite slower approval
    }

    #[test]
    fn empty_candidates_returns_empty() {
        assert!(rank(&[], &[Criterion { name: "x".into(), weight: 1.0, higher_is_better: true }]).is_empty());
    }
}
