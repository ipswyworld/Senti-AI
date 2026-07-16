// KNOWN PRE-EXISTING DEBT — see platform/chronos/src/lib.rs's note. A first
// workspace-wide clippy run under the new deny lints found 71 pre-existing
// unwrap()/panic! call sites across this crate (engine.rs, extractor.rs, and
// the taxation/payroll/banking/quantitative_finance formula modules) —
// tracked in SENTI_TODO.md as a real, separate remediation task given the
// scope, not fixed inline while wiring the lint infrastructure itself.
#![allow(clippy::unwrap_used, clippy::panic)]

pub mod types;
pub mod engine;
pub mod extractor;
pub mod discovery;

#[path = "../compute_engines/mod.rs"]
pub mod compute_engines;

pub use senti_fee_engine::{Formula, ComputeError, ValidationError};
pub use senti_fee_registry as registry;

#[path = "../formulas"]
pub mod formulas {
    pub mod accounting {
        pub mod budget;
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod actuarial {
    }
    pub mod agriculture {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod agriculture_finance {
    }
    pub mod ai_data_science {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod alt_investments {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod asset_management {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod banking {
        pub mod par;
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod banking_risk {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod behavioral_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod business {
    }
    pub mod capital_markets {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod carbon_esg {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod commodities {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod composite_scores {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod corporate_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod crypto {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod fin_planning {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod fintech {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod fixed_income {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod forensics {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod forex_ext {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod gov_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod healthcare {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod healthcare_finance {
    }
    pub mod insurance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod investments {
    }
    pub mod islamic_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod leasing {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod lending {
        pub mod emi;
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod m_and_a {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod macroeconomics {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod markets {
        pub mod forex;
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod microfinance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod niche_sectors {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod non_profit {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod optimization {
    }
    pub mod payment_systems {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod payroll {
        pub mod nssf;
        pub mod sha;
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod pe_vc {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod pensions {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod personal_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod private_equity {
    }
    pub mod procurement {
    }
    pub mod project_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod quantitative_finance {
        pub mod graph_flow;
        pub mod monte_carlo;
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod real_estate {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod risk_management {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod sector_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod statistics {
    }
    pub mod structured_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod supply_chain {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod taxation {
        pub mod paye;
        pub mod tot;
        pub mod vat;
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod trade_finance {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod treasury {
        #[path = "mod.rs"]
        pub mod formulas;
    }
    pub mod valuation {
    }
    pub mod venture_capital {
    }
    pub mod wealth_management {
        #[path = "mod.rs"]
        pub mod formulas;
    }
}
