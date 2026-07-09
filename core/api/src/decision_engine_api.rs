// core/api/src/decision_engine_api.rs
// Track 2 Wave 3.20: thin HTTP wrapper over senti_core::decision_engine.
// Track 3 Wave 3.3: added currency normalization ahead of ranking —
// `senti_core::decision_engine::rank` stays pure/currency-unaware by
// design (see Candidate::currency's doc comment); this wrapper is where
// an actual FX network call is allowed to happen.
use axum::Json;
use senti_core::decision_engine::{rank, Candidate, Criterion, RankedCandidate};
use serde::Deserialize;
use crate::auth::Claims;
use crate::error::AppError;
use crate::adapters::currency_client;

#[derive(Debug, Deserialize)]
pub struct RankPayload {
    pub candidates: Vec<Candidate>,
    pub criteria:   Vec<Criterion>,
    /// Common currency to normalize every currency-denominated criterion
    /// onto before ranking. Defaults to KES (today's overwhelmingly
    /// common case) when omitted.
    #[serde(default = "default_target_currency")]
    pub target_currency: String,
    /// Which criteria names represent currency-denominated amounts (as
    /// opposed to e.g. a duration, a percentage, or a risk score that
    /// never needs FX conversion). Criteria not listed here are left
    /// untouched regardless of a candidate's `currency`.
    #[serde(default)]
    pub currency_denominated_criteria: Vec<String>,
}

fn default_target_currency() -> String { "KES".to_string() }

pub async fn rank_candidates(
    _claims: Claims,
    Json(payload): Json<RankPayload>,
) -> Result<Json<Vec<RankedCandidate>>, AppError> {
    let mut candidates = payload.candidates;

    for candidate in candidates.iter_mut() {
        let Some(from_ccy) = candidate.currency.clone() else { continue };
        if from_ccy.eq_ignore_ascii_case(&payload.target_currency) {
            continue;
        }
        for criterion_name in &payload.currency_denominated_criteria {
            if let Some(raw) = candidate.attributes.get(criterion_name).copied() {
                let converted = currency_client::convert(raw, &from_ccy, &payload.target_currency).await?;
                candidate.attributes.insert(criterion_name.clone(), converted);
            }
        }
        // Ranked on target_currency terms now — record that so a caller
        // reading the response back can tell normalization happened.
        candidate.currency = Some(payload.target_currency.clone());
    }

    Ok(Json(rank(&candidates, &payload.criteria)))
}
