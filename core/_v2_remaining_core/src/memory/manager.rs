use crate::self_model::meta_state::MetaState;
use crate::self_model::ExecutionState;
use crate::ports::MemoryStore;
use crate::brain::classifier::RequestClass;
use crate::types::Intent;
use crate::fee::types::FeeResult;

#[derive(Debug, Clone)]
pub struct MemoryPlan {
    pub load_session: bool,
    pub load_profile: bool,
    pub load_decisions: bool,
}

pub fn plan_loading(
    class: &RequestClass,
    intent: &Intent,
    _meta: &MetaState,
) -> MemoryPlan {
    MemoryPlan {
        load_session: class.needs_semantic_memory() || intent.requires_fee() || matches!(class, RequestClass::Conversational),
        load_profile: true,
        load_decisions: true,
    }
}

pub async fn load(
    user_hash: &str,
    _meta:     &MetaState,
    plan:      &MemoryPlan,
    memory:    &dyn MemoryStore,
    _exec:     &ExecutionState,
) -> String {
    let mut parts: Vec<String> = Vec::new();

    if plan.load_session {
        if let Ok(Some(session)) = memory.read_session(user_hash).await {
            let hist: Vec<String> = session.recent_msgs
                .iter().rev().take(5)
                .map(|m| format!(
                    "{}: {}",
                    m.role.to_uppercase(),
                    &m.content[..m.content.len().min(150)]
                ))
                .collect();
            if !hist.is_empty() {
                parts.push(format!("RECENT CONVERSATION:\n{}", hist.join("\n")));
            }
        }
    }

    if plan.load_profile {
        if let Ok(Some(profile)) = memory.read_profile(user_hash).await {
            let mut lines = vec!["USER PROFILE:".to_string()];
            if let Some(inc) = profile.monthly_income_kes {
                lines.push(format!("  Monthly income: KES {:.0}", inc));
            }
            if let Some(lang) = &profile.language_preference {
                let name = match lang.as_str() {
                    "sw"    => "Swahili",
                    "sheng" => "Sheng",
                    _       => "English",
                };
                lines.push(format!("  Language: {}", name));
            }
            if let Some(goal) = &profile.primary_goal {
                lines.push(format!("  Goal: {}", goal));
            }
            if let Some(emp) = &profile.employment_type {
                lines.push(format!("  Employment: {}", emp));
            }
            if lines.len() > 1 {
                parts.push(lines.join("\n"));
            }
        }
    }

    if plan.load_decisions {
        // Load recent computations for context consistency
        // Kept light
    }

    let full = parts.join("\n\n");
    if full.len() > 800 {
        full[..800].to_string() + "\n...(truncated)"
    } else {
        full
    }
}

pub async fn write_after_query(
    user_hash: &str,
    _query: &str,
    intent: &str,
    fee_result: Option<&FeeResult>,
    memory: &dyn MemoryStore,
) {
    if let Some(fee) = fee_result {
        if fee.is_complete {
            let mut facts = std::collections::HashMap::new();
            if intent == "CheckTaxPaye" {
                if let Some(gross_calc) = fee.calculations.iter().find(|c| c.label == "Gross salary") {
                    facts.insert("monthly_income_kes".to_string(), serde_json::json!(gross_calc.value));
                    
                    let validated = crate::ports::memory_store::ValidatedFacts {
                        source: crate::ports::memory_store::WriteSource::FeeOutput,
                        facts,
                        confidence: 1.0,
                    };
                    let _ = memory.write_profile(user_hash, &validated).await;
                }
            }
        }
    }
}
