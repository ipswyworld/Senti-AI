// agents/runtime/src/metrics.rs
// MetricsManager tracks execution costs and latency metrics

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CostMetric {
    pub total_cost_tokens: u64,
    pub api_charge_usd:     f64,
}

#[derive(Debug, Default)]
struct MetricsState {
    agent_costs: HashMap<String, CostMetric>,
    latencies:   HashMap<String, Vec<u64>>, // action -> latencies in ms
}

#[derive(Debug, Clone)]
pub struct MetricsManager {
    state: Arc<Mutex<MetricsState>>,
}

impl MetricsManager {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MetricsState::default())),
        }
    }

    pub fn record_cost(&self, agent_id: &str, tokens: u64, charge: f64) {
        let mut state = self.state.lock().expect("MetricsState mutex poisoned by a prior panicking holder");
        let entry = state.agent_costs.entry(agent_id.to_string())
            .or_insert(CostMetric {
                total_cost_tokens: 0,
                api_charge_usd: 0.0,
            });
        entry.total_cost_tokens += tokens;
        entry.api_charge_usd += charge;
    }

    pub fn record_latency(&self, action: &str, ms: u64) {
        let mut state = self.state.lock().expect("MetricsState mutex poisoned by a prior panicking holder");
        state.latencies.entry(action.to_string())
            .or_default()
            .push(ms);
    }

    pub fn get_agent_cost(&self, agent_id: &str) -> Option<CostMetric> {
        let state = self.state.lock().expect("MetricsState mutex poisoned by a prior panicking holder");
        state.agent_costs.get(agent_id).cloned()
    }
}
