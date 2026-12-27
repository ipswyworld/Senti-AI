// core/api/src/explainability_api.rs
//
// Track 2 [Backend] #52: Trust & Explainability Layer - HTTP surface.
// senti_core::brain::explainability::assess() (real, tested) had zero
// callers anywhere in the repo before this pass (confirmed via grep,
// not assumed) - no route, and the one real caller path
// (brain::pipeline::process, wired onto StructuredResponse::
// trust_assessment() this same pass) isn't itself reachable from any
// core/api route yet (confirmed separately - nothing in core/api calls
// brain::pipeline::process). This endpoint makes the real heuristic
// independently callable over HTTP today, for any caller holding a
// ResponseConfidence-shaped result (fee_used + sources), rather than
// waiting on brain::pipeline's own wiring.

use axum::Json;
use serde::Deserialize;
use senti_core::brain::assembler::ResponseConfidence;
use senti_core::brain::explainability::{assess, TrustAssessment};

#[derive(Debug, Deserialize)]
pub struct AssessTrustPayload {
    pub overall:   String,
    pub fee_used:   bool,
    #[serde(default)]
    pub sources:     Vec<String>,
}

pub async fn assess_trust(Json(payload): Json<AssessTrustPayload>) -> Json<TrustAssessment> {
    let confidence = ResponseConfidence {
        overall: payload.overall, fee_used: payload.fee_used, sources: payload.sources, model_version: None,
    };
    Json(assess(&confidence))
}
