// swarms/customer_swarm/src/business.rs
pub struct BusinessSwarm;
impl BusinessSwarm {
    pub fn get_agents() -> Vec<&'static str> {
        vec![
            "Accounting Agent",
            "Bookkeeping Agent",
            "Payroll Agent",
            "HR Agent",
            "CRM Agent",
            "Inventory Agent",
            "Procurement Agent",
            "Treasury Agent",
            "Audit Agent",
            "Tax Compliance Agent",
            "Risk Agent",
            "Business Intelligence Agent",
            "Forecasting Agent",
            "Strategy Agent",
            "Operations Agent",
            "Marketing Agent",
            "Sales Agent",
            "Project Management Agent",
        ]
    }
}
