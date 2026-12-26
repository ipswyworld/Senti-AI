// core/src/brain/explainability.rs
//
// Track 2 Wave 3.19: Trust & Explainability Layer — first slice.
//
// `StructuredResponse.confidence` (overall/fee_used/sources) already
// exists and is populated on every response — this module doesn't
// replace it, it's the missing analysis layer on top: a simple, honest
// hallucination-risk heuristic (an answer with no FEE computation behind
// it and no named sources is pure LLM narration with nothing grounding
// it — the highest-risk shape) and a human-readable trust summary a
// caller can surface alongside the answer. Real citation-engine-grade
// source attribution (pointing at a specific document/regulation
// paragraph) needs the knowledge ingestion pipelines and RAG/KAG search
// that don't exist yet (see the knowledge_worker's `/know/rag`/`/know/kag`
// "not yet implemented" stubs from Wave 3.17) — this is the reachable
// first slice given what's actually computable today.

use crate::brain::assembler::{ResponseConfidence, StructuredResponse};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HallucinationRisk {
    /// A real calculation engine or named tool/source backs this answer.
    Low,
    /// Some grounding exists (either FEE was used, or at least one source
    /// is named) but not both.
    Medium,
    /// Pure narration: no FEE computation, no named sources. Not proof of
    /// a hallucination, just the honest fact that nothing is grounding
    /// this specific answer beyond the model's own generation.
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustAssessment {
    pub hallucination_risk: HallucinationRisk,
    pub grounded_by_fee:     bool,
    pub source_count:        usize,
    pub summary:             String,
}

pub fn assess(confidence: &ResponseConfidence) -> TrustAssessment {
    let source_count = confidence.sources.len();
    let grounded_by_fee = confidence.fee_used;

    // Guarded arms don't prove exhaustiveness to rustc even when they
    // logically are (the `n > 0` guard and the `0` case together cover
    // every `usize`) — order the unconditional `0` case first and let the
    // final arm catch everything else unconditionally instead.
    let risk = match (grounded_by_fee, source_count) {
        (true, _) => HallucinationRisk::Low,
        (false, 0) => HallucinationRisk::High,
        (false, _) => HallucinationRisk::Medium,
    };

    let summary = match risk {
        HallucinationRisk::Low => format!(
            "Grounded by a deterministic calculation ({} source{}); numbers in this answer are computed, not generated.",
            source_count, if source_count == 1 { "" } else { "s" }
        ),
        HallucinationRisk::Medium => format!(
            "Partially grounded — {} named source{}, but no direct calculation behind this specific answer.",
            source_count, if source_count == 1 { "" } else { "s" }
        ),
        HallucinationRisk::High => "No calculation and no named sources behind this answer — treat it as the model's own reasoning, not a verified fact.".to_string(),
    };

    TrustAssessment { hallucination_risk: risk, grounded_by_fee, source_count, summary }
}

pub fn assess_response(response: &StructuredResponse) -> TrustAssessment {
    assess(&response.confidence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fee_used_is_always_low_risk_regardless_of_sources() {
        let c = ResponseConfidence { overall: "exact".to_string(), fee_used: true, sources: vec![], model_version: None };
        assert_eq!(assess(&c).hallucination_risk, HallucinationRisk::Low);
    }

    #[test]
    fn sources_without_fee_is_medium_risk() {
        let c = ResponseConfidence { overall: "moderate".to_string(), fee_used: false, sources: vec!["llm_worker".to_string()], model_version: None };
        assert_eq!(assess(&c).hallucination_risk, HallucinationRisk::Medium);
    }

    #[test]
    fn nothing_grounding_it_is_high_risk() {
        let c = ResponseConfidence { overall: "moderate".to_string(), fee_used: false, sources: vec![], model_version: None };
        assert_eq!(assess(&c).hallucination_risk, HallucinationRisk::High);
    }
}
