// swarms/team_swarm/src/finance.rs
pub struct FinanceSwarm;
impl FinanceSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec!["Revenue Agent", "Billing Agent", "Subscription Agent", "Cost Agent", "Budget Agent", "Forecast Agent", "Treasury Agent", "Accounting Agent"]
    }
}
