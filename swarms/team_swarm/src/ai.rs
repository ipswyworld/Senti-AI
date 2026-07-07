// swarms/team_swarm/src/ai.rs
pub struct AiSwarm;
impl AiSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Model Training Agent", "Fine-tuning Agent", "Evaluation Agent", "Dataset Agent", "Benchmark Agent", "Prompt Engineering Agent", "Reasoning Agent", "Alignment Agent", "Model Monitoring Agent"]
    }
}
